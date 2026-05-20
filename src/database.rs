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
    io::Read,
    path::{Path, PathBuf},
};

use anyhow::Result;

// =========================================================================================

pub struct Database {
    pub artists: DatabaseFile,
    pub albumn: DatabaseFile,
    pub genre: DatabaseFile,
    pub title: DatabaseFile,
    pub filename: DatabaseFile,
    pub composer: DatabaseFile,
    pub comment: DatabaseFile,
    pub albumn_artist: DatabaseFile,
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

        let artist_path = path.join("database_0.tcd");
        let album_path = path.join("database_1.tcd");
        let genre_path = path.join("database_2.tcd");
        let title_path = path.join("database_3.tcd");
        let filename_path = path.join("database_4.tcd");
        let composer_path = path.join("database_5.tcd");
        let comment_path = path.join("database_6.tcd");
        let album_artist_path = path.join("database_7.tcd");
        let grouping_path = path.join("database_8.tcd");
        let canonical_artist_path = path.join("database_12.tcd");

        let database_index_path = path.join("database_idx.tcd");

        println!("Loading Artists Database");
        let artists = DatabaseFile::read_file(&artist_path).unwrap();
        println!("Loading Album Database");
        let album = DatabaseFile::read_file(&album_path).unwrap();
        println!("Loading Genre Database");
        let genre = DatabaseFile::read_file(&genre_path).unwrap();
        println!("Loading Title Database");
        let title = DatabaseFile::read_file(&title_path).unwrap();
        println!("Loading Filename Database");
        let filename = DatabaseFile::read_file(&filename_path).unwrap();
        println!("Loading Composer Database");
        let composer = DatabaseFile::read_file(&composer_path).unwrap();
        println!("Loading Comment Database");
        let comment = DatabaseFile::read_file(&comment_path).unwrap();
        println!("Loading Album Artist Database");
        let album_artist = DatabaseFile::read_file(&album_artist_path).unwrap();
        println!("Loading Grouping Database");
        let grouping = DatabaseFile::read_file(&grouping_path).unwrap();
        println!("Loading Canonical Artist Database");
        let canonical_artist = DatabaseFile::read_file(&canonical_artist_path).unwrap();
        println!("Loading Index Database");
        let index = DatabaseIndex::read_file(&database_index_path).unwrap();

        let new = Self {
            artists,
            albumn: album,
            genre,
            title,
            filename,
            composer,
            comment,
            albumn_artist: album_artist,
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
    pub byte_offset: usize,
    /// Length (in bytes) of the data portion of the entry
    pub data_length: u32,
    /// Index of the item in the master index (Only applies to database_3 and _4.tcd)
    pub master_index: u32,
    /// The entry's Data
    // pub data: Vec<u8>,
    pub data: String,
}

// =========================================================================================

impl DatabaseFile {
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
        let values: &[u32] = bytemuck::cast_slice(bytes.get(0..12).unwrap());

        let database_version = values[0];
        let data_size = values[1];
        let entries_len = values[2];

        // let header = Header {
        //     database_version,
        //     data_size,
        //     entries,
        // };

        let mut byte_index = 12;

        let entries = (0..entries_len)
            .map(|_| {
                let starting_byte_index = byte_index;
                // while byte_index % 4 != 0 {
                //     byte_index += 1;
                // }

                // println!("1 - index = {byte_index}");
                // let values: &[u32] =
                //     bytemuck::cast_slice(bytes.get(byte_index..byte_index + 8).unwrap());

                let entry_bytes = bytes.get(byte_index..byte_index + 8).unwrap();
                let entry_bytes = entry_bytes.iter().copied().collect::<Vec<_>>();
                let values: &[u32] = bytemuck::cast_slice(&entry_bytes);

                byte_index += 8;

                let data_length = values[0];
                let master_index = values[1];

                let data = bytes
                    .get(byte_index..byte_index + data_length as usize)
                    .unwrap();

                byte_index += data_length as usize;

                assert_eq!(
                    byte_index,
                    starting_byte_index + data_length as usize + 8 as usize
                );

                let data = data.iter().copied().collect::<Vec<_>>();

                let str_data = String::from_utf8(data.clone()).unwrap();
                // println!("Data = {str_data:?}");

                DatabaseEntry {
                    byte_offset: starting_byte_index,
                    data_length,
                    master_index,
                    data: str_data,
                }
            })
            .collect::<Vec<_>>();

        assert_eq!(byte_index - 12, data_size as usize);

        Ok(DatabaseFile {
            database_version,
            data_size,
            entries_len,
            entries,
        })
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
    pub albumn_artist: u32,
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
    // pub flags: DatabaseIndexEntryFlags,
    pub flags: i32,
}

bitflags::bitflags! {
    pub struct DatabaseIndexEntryFlags: i32 {
        /// file's mtime changed since rockbox last saw it.
        /// for simplicity reasons, rockbox creates a new entry in the index when this
        /// happens, and flags the old one DELETED
        const FLAG_DELETED =     0b00000001; // 1
        /// filename is a dircache pointer. Only affects the in-RAM DB, not the one on disk
        const FLAG_DIRCACHE =    0b00000010; // 2
        /// numeric data in for the track was modified
        const FLAG_DIRTY =       0b00000100; // 4
        /// track number was generated from the filename because the tag was missing
        const FLAG_TRKNUMGEN =   0b00001000; // 8
        /// "statistics data has been resurrected". An entry flagged as DELETED was found
        /// to have data matching this entry's, so staistical data was restored from this
        /// DELETED entry.
        const FLAG_RESURRECTED = 0b00010000; // 16
    }
}

// =========================================================================================

impl DatabaseIndex {
    pub fn read_file(path: &Path) -> Result<Self> {
        let mut f = File::open(path)?;
        let metadata = metadata(path)?;
        let mut buffer = vec![0; metadata.len() as usize];
        f.read(&mut buffer)?;

        Self::read_bytes(&buffer)
    }

    pub fn read_bytes(bytes: &[u8]) -> Result<Self> {
        let values: &[u32] = bytemuck::cast_slice(bytes.get(0..24).unwrap());

        let database_version = values[0];
        let data_size = values[1];
        let entries_len = values[2];
        let serial = values[3];
        let commit_id = values[4];
        let dirty = values[5];

        let mut byte_index = 24;

        let entries = (0..entries_len)
            .map(|_| {
                //

                const DATABASE_INDEX_ENTRY_SIZE: usize = 4;
                const DATABASE_INDEX_ENTRY_LEN: usize = 24;

                let range =
                    byte_index..byte_index + DATABASE_INDEX_ENTRY_LEN * DATABASE_INDEX_ENTRY_SIZE;

                let values: &[u32] = bytemuck::cast_slice(bytes.get(range).unwrap());

                let flags: &i32 = bytemuck::cast_ref(&values[23]);
                // println!("Flags = {flags}");
                // let flags = DatabaseIndexEntryFlags::from_bits(*flags).unwrap();
                let flags = *flags;

                byte_index += DATABASE_INDEX_ENTRY_LEN * DATABASE_INDEX_ENTRY_SIZE;

                DatabaseIndexEntry {
                    artist: values[0],
                    album: values[1],
                    genre: values[2],
                    title: values[3],
                    filename: values[4],
                    composer: values[5],
                    comment: values[6],
                    albumn_artist: values[7],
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
                }
            })
            .collect::<Vec<_>>();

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
