// =========================================================================================
// https://www.rockbox.org/wiki/TagcacheDBFormat

//  database_0.tcd (artist)
// database_1.tcd (album)
// database_2.tcd (genre)
// database_3.tcd (title)
// database_4.tcd (filename)
// database_5.tcd (composer)
// database_6.tcd (comment)
// database_7.tcd (albumartist)
// database_8.tcd (grouping)
// database_12.tcd (canonical artist (virtual tag))
// database_idx.tcd

use std::{
    fs::{File, metadata},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

// =========================================================================================

#[derive(Debug)]
pub enum DatabaseType {
    Artist,
    Album,
    Genre,
    Title,
    Filename,
    Composer,
    Comment,
    AlbumArtist,
    Grouping,
    CanonicalArtist,
}

impl DatabaseType {
    pub fn get_path(&self, path: impl Into<PathBuf>) -> PathBuf {
        let index = match self {
            DatabaseType::Artist => 0,
            DatabaseType::Album => 1,
            DatabaseType::Genre => 2,
            DatabaseType::Title => 3,
            DatabaseType::Filename => 4,
            DatabaseType::Composer => 5,
            DatabaseType::Comment => 6,
            DatabaseType::AlbumArtist => 7,
            DatabaseType::Grouping => 8,
            DatabaseType::CanonicalArtist => 12,
        };

        let path = path.into();
        path.join(format!("database_{index}.tcd"))
    }

    pub fn get_entry_offset(&self, path: impl Into<PathBuf>, offset: u64) -> Result<DatabaseEntry> {
        let path = self.get_path(path);
        DatabaseEntry::from_file_offset(path, offset)
    }

    pub fn get_database(&self, path: impl Into<PathBuf>) -> Result<DatabaseFile> {
        let path = self.get_path(path);
        println!("Loading {self:?} database");
        DatabaseFile::read_file(path)
    }
}

// =========================================================================================

pub struct Database {
    pub artists: DatabaseFile,
    pub album: DatabaseFile,
    pub genre: DatabaseFile,
    pub title: DatabaseFile,
    pub filename: DatabaseFile,
    pub composer: DatabaseFile,
    pub comment: DatabaseFile,
    pub album_artist: DatabaseFile,
    pub grouping: DatabaseFile,
    pub canonical_artist: DatabaseFile,

    pub index: DatabaseIndex,
}

impl Database {
    pub fn load_dir(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();

        if !path.is_dir() {
            anyhow::bail!("Path {:?} is not a directory", path);
        }

        let artists = DatabaseType::Artist.get_database(&path)?;
        let album = DatabaseType::Album.get_database(&path)?;
        let genre = DatabaseType::Genre.get_database(&path)?;
        let title = DatabaseType::Title.get_database(&path)?;
        let filename = DatabaseType::Filename.get_database(&path)?;
        let composer = DatabaseType::Composer.get_database(&path)?;
        let comment = DatabaseType::Comment.get_database(&path)?;
        let album_artist = DatabaseType::AlbumArtist.get_database(&path)?;
        let grouping = DatabaseType::Grouping.get_database(&path)?;
        let canonical_artist = DatabaseType::CanonicalArtist.get_database(&path)?;

        println!("Loading Index Database");
        let database_index_path = path.join("database_idx.tcd");
        let index = DatabaseIndex::read_file(&database_index_path).unwrap();

        let new = Self {
            artists,
            album,
            genre,
            title,
            filename,
            composer,
            comment,
            album_artist,
            grouping,
            canonical_artist,
            index,
        };

        Ok(new)
    }
}

// =========================================================================================

pub struct DatabaseFile {
    /// Database Version
    pub database_version: u32,
    /// Size (in bytes) of the non-header part of the file
    pub data_size: u32,
    /// Number of entries in the file
    pub entries_len: u32,
    pub entries: Vec<DatabaseEntry>,
}

pub struct DatabaseEntry {
    pub byte_offset: u32,
    /// Length (in bytes) of the data portion of the entry
    pub data_length: u32,
    /// Index of the item in the master index (Only applies to database_3 and _4.tcd)
    pub master_index: u32,
    /// The entry's Data
    pub data: String,
}

// =========================================================================================

impl DatabaseFile {
    const HEADER_BYTES: usize = 12;

    pub fn read_file(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();

        if !path.is_file() {
            anyhow::bail!("Path {:?} is not a file", path);
        }

        let mut f = File::open(&path)?;
        let metadata = metadata(&path)?;
        let mut buffer = vec![0; metadata.len() as usize];
        f.read(&mut buffer)?;

        Self::read_bytes(&buffer)
    }

    pub fn read_bytes(bytes: &[u8]) -> Result<Self> {
        let values: &[u32] = bytemuck::cast_slice(bytes.get(0..Self::HEADER_BYTES).unwrap());

        let database_version = values[0];
        let data_size = values[1];
        let entries_len = values[2];

        let mut byte_index = Self::HEADER_BYTES;

        let entries = (0..entries_len)
            .map(|_| {
                let starting_byte_index = byte_index;

                let entry = DatabaseEntry::from_bytes_offset(bytes, starting_byte_index).unwrap();
                byte_index += 8 + entry.data_length as usize;
                entry
            })
            .collect::<Vec<_>>();

        assert_eq!(byte_index - Self::HEADER_BYTES, data_size as usize);

        Ok(DatabaseFile {
            database_version,
            data_size,
            entries_len,
            entries,
        })
    }
}

impl DatabaseEntry {
    const HEADER_BYTES: usize = 8;

    pub fn from_file_offset(path: impl Into<PathBuf>, offset: u64) -> Result<Self> {
        let mut f = File::open(path.into())?;
        f.seek(SeekFrom::Start(offset))?;
        let mut buf = vec![0; Self::HEADER_BYTES];
        f.read_exact(&mut buf)?;

        let header_values: &[u32] = bytemuck::cast_slice(&buf);

        let data_length = header_values[0];
        let master_index = header_values[1];

        // f.seek(SeekFrom::Current(Self::HEADER_BYTES as i64))?;
        let mut buf = vec![0; data_length as usize];
        f.read_exact(&mut buf)?;

        let str_data = String::from_utf8(buf)?;

        let new = Self {
            byte_offset: offset as u32,
            data_length,
            master_index,
            data: str_data,
        };

        Ok(new)
    }

    pub fn from_bytes_offset(bytes: &[u8], offset: usize) -> Result<Self> {
        let header_bytes = bytes
            .get(offset..offset + Self::HEADER_BYTES)
            .with_context(|| {
                format!(
                    "Failed to get header bytes: Invalid range ({}..{})",
                    offset,
                    offset + 8
                )
            })?;

        let header_bytes = header_bytes.iter().copied().collect::<Vec<_>>();

        let header_values: &[u32] = bytemuck::cast_slice(&header_bytes);
        let data_length = header_values[0];
        let master_index = header_values[1];

        // Skip header
        let data_offset = offset + Self::HEADER_BYTES;
        let byte_data = bytes
            .get(data_offset..data_offset + data_length as usize)
            .with_context(|| {
                format!(
                    "Failed to get data bytes: Invalid range ({}..{})",
                    data_offset,
                    data_offset + data_length as usize
                )
            })?;

        // String::from_utf8 requires owned vec
        let owned_byte_data = byte_data.iter().copied().collect::<Vec<_>>();
        let str_data = String::from_utf8(owned_byte_data)?;

        let new = DatabaseEntry {
            byte_offset: offset as u32,
            data_length,
            master_index,
            data: str_data,
        };

        Ok(new)
    }

    pub fn get_data_stripped(&self) -> &str {
        &self
            .data
            .split_once('\0')
            .map(|val| val.0)
            .unwrap_or_default()
    }
}

// =========================================================================================

pub struct DatabaseIndex {
    /// Database Version (first three bytes are TCH, last byte is the version)
    pub database_version: u32,
    /// Size (in bytes) of the non-header part of the file
    pub data_size: u32,
    /// Number of entries in the file
    pub entries_len: u32,
    /// Serial (used for last played)
    pub serial: u32,
    /// Commit id (increments by 1 each commit)
    pub commit_id: u32,
    /// Dirty (if true, db commit has failed and the db is broken)
    pub dirty: u32,
    pub entries: Vec<DatabaseIndexEntry>,
}

#[repr(C)]
#[derive(Debug, Clone)]
pub struct DatabaseIndexEntry {
    /// Byte offset for tag file
    pub artist: u32,
    /// Byte offset for tag file
    pub album: u32,
    /// Byte offset for tag file
    pub genre: u32,
    /// Byte offset for tag file
    pub title: u32,
    /// Byte offset for tag file
    pub filename: u32,
    /// Byte offset for tag file
    pub composer: u32,
    /// Byte offset for tag file
    pub comment: u32,
    /// Byte offset for tag file
    pub album_artist: u32,
    /// Byte offset for tag file
    pub grouping: u32,
    pub year: u32,
    pub disc_number: u32,
    pub track_number: u32,
    /// Byte offset for tag file
    pub canonical_artist: u32,
    pub bitrate: u32,
    /// In milliseconds
    pub length: u32,
    pub play_count: u32,
    pub rating: u32,
    pub playtime: u32,
    pub last_played: u32,
    pub commit_id: u32,
    /// See link above
    pub mtime: u32,
    /// Elapsed time of last playback for automatic resume
    pub last_elapsed: u32,
    /// Last offset into the file for automatic resume
    pub last_offset: u32,
    /// See link above
    pub flags: i32,
}

// bitflags::bitflags! {
//     /// # Matching files for resurrection
//     ///
//     /// The tagcache source lays out the following conditions for statistical data resurrection:
//     ///
//     /// * tag_length must match exactly
//     /// * if tag_filename matches as well, no further checking is required
//     /// * at least two of the tag_artist, tag_album, and tag_title hashes must match
//     pub struct DatabaseIndexEntryFlags: i32 {
//         /// file's mtime changed since rockbox last saw it.
//         /// for simplicity reasons, rockbox creates a new entry in the index when this
//         /// happens, and flags the old one DELETED
//         const FLAG_DELETED =     0b00000001; // 1
//         /// filename is a dircache pointer. Only affects the in-RAM DB, not the one on disk
//         const FLAG_DIRCACHE =    0b00000010; // 2
//         /// numeric data in for the track was modified
//         const FLAG_DIRTY =       0b00000100; // 4
//         /// track number was generated from the filename because the tag was missing
//         const FLAG_TRKNUMGEN =   0b00001000; // 8
//         /// "statistics data has been resurrected". An entry flagged as DELETED was found
//         /// to have data matching this entry's, so staistical data was restored from this
//         /// DELETED entry.
//         const FLAG_RESURRECTED = 0b00010000; // 16
//     }
// }

// =========================================================================================

impl DatabaseIndex {
    const HEADER_BYTES: usize = 24;
    const ENTRY_SIZE: usize = 4 * 24;

    pub fn write_bytes_offset(&self, path: impl Into<PathBuf>, offset: u64) -> Result<()> {
        assert!((offset as usize - Self::HEADER_BYTES) % Self::ENTRY_SIZE == 0);

        let database_index_path = path.into().join("database_idx.tcd");

        let mut f = File::open(database_index_path)?;
        f.seek(SeekFrom::Start(offset))?;
        // let mut buf = vec![0; Self::HEADER_BYTES];
        // f.read_exact(&mut buf)?;

        // let bytes: &[u8] = bytemuck::cast_slice(&[self]);
        // f.write

        // let header_values: &[u32] = bytemuck::cast_slice(&buf);

        // let data_length = header_values[0];
        // let master_index = header_values[1];

        // // f.seek(SeekFrom::Current(Self::HEADER_BYTES as i64))?;
        // let mut buf = vec![0; data_length as usize];
        // f.read_exact(&mut buf)?;

        // let str_data = String::from_utf8(buf)?;

        // let new = Self {
        //     byte_offset: offset as u32,
        //     data_length,
        //     master_index,
        //     data: str_data,
        // };

        todo!();
    }

    pub fn read_file(path: &Path) -> Result<Self> {
        let mut f = File::open(path)?;
        let metadata = metadata(path)?;
        let mut buffer = vec![0; metadata.len() as usize];
        f.read(&mut buffer)?;

        Self::read_bytes(&buffer)
    }

    pub fn read_bytes(bytes: &[u8]) -> Result<Self> {
        let values: &[u32] = bytemuck::cast_slice(bytes.get(0..Self::HEADER_BYTES).unwrap());

        let database_version = values[0];
        let data_size = values[1];
        let entries_len = values[2];
        let serial = values[3];
        let commit_id = values[4];
        let dirty = values[5];

        let mut byte_index = Self::HEADER_BYTES;

        let entries = (0..entries_len)
            .map(|_| {
                let range = byte_index..byte_index + Self::ENTRY_SIZE;

                let values: &[u32] = bytemuck::cast_slice(bytes.get(range).unwrap());

                let flags: &i32 = bytemuck::cast_ref(&values[23]);
                // let flags = DatabaseIndexEntryFlags::from_bits(*flags).unwrap();
                let flags = *flags;

                byte_index += Self::ENTRY_SIZE;

                let entry = DatabaseIndexEntry {
                    artist: values[0],
                    album: values[1],
                    genre: values[2],
                    title: values[3],
                    filename: values[4],
                    composer: values[5],
                    comment: values[6],
                    album_artist: values[7],
                    grouping: values[8],
                    year: values[9],
                    disc_number: values[10],
                    track_number: values[11],
                    canonical_artist: values[12],
                    bitrate: values[13],
                    length: values[14],
                    play_count: values[15],
                    rating: values[16],
                    playtime: values[17],
                    last_played: values[18],
                    commit_id: values[19],
                    mtime: values[20],
                    last_elapsed: values[21],
                    last_offset: values[22],
                    flags,
                };

                entry
            })
            .collect::<Vec<_>>();

        // TODO - find out why this is completely wrong
        // assert_eq!(byte_index, data_size as usize - 24);

        Ok(DatabaseIndex {
            database_version,
            data_size,
            entries_len,
            serial,
            commit_id,
            dirty,
            entries,
        })
    }
}

// =========================================================================================
