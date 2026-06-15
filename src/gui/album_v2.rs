// =========================================================================================

use std::collections::HashSet;

use anyhow::Result;
use eframe::egui;

use crate::database::{Database, DatabaseType};

// =========================================================================================

pub struct AlbumV2List {
    albums: Vec<AlbumEntry>,
    inspecting: Option<AlbumInspector>,
}

struct AlbumEntry {
    offset: u32,
    name: String,
    artists: Vec<String>,
    songs: usize,
}

// -----------------------------------------------------------

struct AlbumInspector {
    album_name: String,
    artists: Vec<String>,
    songs: Vec<AlbumSongEntry>,
}

struct AlbumSongEntry {
    title: String,
    artist: String,
    genre: String,
    filename: String,
    composer: String,
    comment: String,
    album_artist: String,
    canonical_artist: String,
    grouping: String,

    year: u32,
    disc_number: u32,
    track_number: u32,
    bitrate: u32,
    length: u32,
    play_count: u32,
    rating: u32,
    playtime: u32,
    last_played: u32,
    commit_id: u32,
    mtime: u32,
    last_elapsed: u32,
    last_offset: u32,
    flags: i32,
}

// =========================================================================================

impl AlbumV2List {
    pub fn new(database: &Database) -> Self {
        let albums = database
            .album
            .entries
            .iter()
            .map(|album| {
                // Get all songs in this album
                let entries = database
                    .index
                    .entries
                    .iter()
                    .filter(|entry| entry.album == album.byte_offset);

                let mut artists: HashSet<u32> = HashSet::default();
                let mut songs = 0;

                entries.for_each(|entry| {
                    artists.insert(entry.artist);
                    songs += 1;
                });

                let artists = artists
                    .into_iter()
                    .map(|offset| {
                        database
                            .artists
                            .entries
                            .iter()
                            .find(|artist| artist.byte_offset == offset)
                            .unwrap()
                            .get_data_stripped()
                            .to_string()
                    })
                    .collect::<Vec<_>>();

                let v2_entry = AlbumEntry {
                    offset: album.byte_offset,
                    name: album.get_data_stripped().to_string(),
                    artists: artists,
                    songs: songs,
                };

                v2_entry
            })
            .collect::<Vec<_>>();

        Self {
            albums,
            inspecting: None,
        }
    }

    pub fn ui(&mut self, database: &Database, ui: &mut egui::Ui) {
        match &mut self.inspecting {
            Some(inspector) => {
                if inspector.ui(ui) {
                    self.inspecting = None;
                }
            }
            None => self.show_list(database, ui),
        }
    }

    fn show_list(&mut self, database: &Database, ui: &mut egui::Ui) {
        const MIN_COL_WIDTH: f32 = 100.;
        const MAX_COL_WIDTH: f32 = 250.;

        let min_columns = (ui.available_width() / MIN_COL_WIDTH).floor() as usize;
        let max_columns = (ui.available_width() / MAX_COL_WIDTH).floor() as usize;

        let columns = usize::min(min_columns, max_columns);

        let scroll = egui::ScrollArea::vertical().id_salt("AlbumV2ListScroll");
        scroll.show(ui, |ui| {
            ui.columns(columns, |uis| {
                self.albums.iter().enumerate().for_each(|(index, entry)| {
                    let ui = &mut uis[index % columns];

                    ui.group(|ui| {
                        ui.take_available_width();
                        ui.set_height(300.);

                        ui.vertical_centered(|ui| {
                            ui.heading(&entry.name);
                            ui.label(format!("Songs: {}", entry.songs));
                            ui.label(format!("Artists: {:?}", entry.artists));
                        });

                        if ui.button("Goto Entry").clicked() {
                            self.inspecting = Some(AlbumInspector::new(entry, database).unwrap());
                        }
                    });
                });
            });
        });
    }
}

// =========================================================================================

impl AlbumInspector {
    pub fn new(album_entry: &AlbumEntry, database: &Database) -> Result<Self> {
        let mut song_entries = database
            .index
            .entries
            .iter()
            .filter(|index_entry| index_entry.album == album_entry.offset)
            .map(|index_entry| {
                //

                let get_data = |data_type: DatabaseType, offset: u64| -> String {
                    data_type
                        .get_entry_offset("./", offset)
                        .unwrap()
                        .get_data_stripped()
                        .to_string()
                };

                let title = get_data(DatabaseType::Title, index_entry.title as u64);
                let artist = get_data(DatabaseType::Artist, index_entry.artist as u64);
                let genre = get_data(DatabaseType::Genre, index_entry.genre as u64);
                let filename = get_data(DatabaseType::Filename, index_entry.filename as u64);
                let composer = get_data(DatabaseType::Composer, index_entry.composer as u64);
                let comment = get_data(DatabaseType::Comment, index_entry.comment as u64);
                let album_artist =
                    get_data(DatabaseType::AlbumArtist, index_entry.album_artist as u64);
                let canonical_artist = get_data(
                    DatabaseType::CanonicalArtist,
                    index_entry.canonical_artist as u64,
                );
                let grouping = get_data(DatabaseType::Grouping, index_entry.grouping as u64);

                AlbumSongEntry {
                    title,
                    artist,
                    genre,
                    filename,
                    composer,
                    comment,
                    album_artist,
                    canonical_artist,
                    grouping,

                    year: index_entry.year,
                    disc_number: index_entry.disc_number,
                    track_number: index_entry.track_number,
                    bitrate: index_entry.bitrate,
                    length: index_entry.length,
                    play_count: index_entry.play_count,
                    rating: index_entry.rating,
                    playtime: index_entry.playtime,
                    last_played: index_entry.last_played,
                    commit_id: index_entry.commit_id,
                    mtime: index_entry.mtime,
                    last_elapsed: index_entry.last_elapsed,
                    last_offset: index_entry.last_offset,
                    flags: index_entry.flags,
                }
            })
            .collect::<Vec<_>>();

        song_entries.sort_by(|a, b| a.track_number.cmp(&b.track_number));

        let new = Self {
            album_name: album_entry.name.clone(),
            artists: album_entry.artists.clone(),
            songs: song_entries,
        };

        Ok(new)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        if ui.button("Back").clicked() {
            return true;
        }

        ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();

        ui.heading(&self.album_name);
        ui.label(format!("Artists: {:?}", self.artists));

        let scroll = egui::ScrollArea::both().id_salt("AlbumV2SongScroll");
        scroll.show(ui, |ui| {
            let grid = egui::Grid::new("AlbumV2SongGrid").striped(true);
            grid.show(ui, |ui| {
                ui.label("");

                ui.label("Title");
                ui.label("artist");
                ui.label("genre");
                ui.label("filename");
                ui.label("composer");
                ui.label("comment");
                ui.label("album_artist");
                ui.label("canonical_artist");
                ui.label("grouping");

                ui.label("year");
                ui.label("disc_number");
                ui.label("track_number");
                ui.label("bitrate");
                ui.label("length");
                ui.label("play_count");
                ui.label("rating");
                ui.label("playtime");
                ui.label("last_played");
                ui.label("commit_id");
                ui.label("mtime");
                ui.label("last_elapsed");
                ui.label("last_offset");
                ui.label("flags");
                ui.end_row();

                self.songs.iter().for_each(|song| {
                    ui.label(&song.title);
                    ui.label(&song.artist);
                    ui.label(&song.genre);
                    ui.label(&song.filename);
                    ui.label(&song.composer);
                    ui.label(&song.comment);
                    ui.label(&song.album_artist);
                    ui.label(&song.canonical_artist);
                    ui.label(&song.grouping);

                    ui.label(format!("{}", &song.year));
                    ui.label(format!("{}", &song.disc_number));
                    ui.label(format!("{}", &song.track_number));
                    ui.label(format!("{}", &song.bitrate));
                    ui.label(format!("{}", &song.length));
                    ui.label(format!("{}", &song.play_count));
                    ui.label(format!("{}", &song.rating));
                    ui.label(format!("{}", &song.playtime));
                    ui.label(format!("{}", &song.last_played));
                    ui.label(format!("{}", &song.commit_id));
                    ui.label(format!("{}", &song.mtime));
                    ui.label(format!("{}", &song.last_elapsed));
                    ui.label(format!("{}", &song.last_offset));
                    ui.label(format!("{:?}", &song.flags));

                    ui.end_row();
                });
            });
        });

        false
    }
}

// =========================================================================================
