// =========================================================================================

use eframe::egui::{self, Widget};

use crate::database::{Database, DatabaseFile, DatabaseIndexEntry, DatabaseIndexEntryFlags};

mod album_v2;

// =========================================================================================

pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        ..Default::default()
    };

    eframe::run_native(
        "Rockbox Database Tool",
        options,
        Box::new(|cc| {
            let ctx = cc.egui_ctx.clone();
            egui_extras::install_image_loaders(&ctx);
            Ok(Box::new(App::new(ctx)))
        }),
    )
}

// =========================================================================================

pub struct App {
    _ctx: egui::Context,
    database: Database,
    screen: Screen,
}

enum Screen {
    Index,
    Inspector(Inspector),

    Artists,
    Album,
    Genre,
    Title,
    Filename,
    Composer,
    Comment,
    AlbumArtist,
    Grouping,
    CanonicalArtist,

    V2Artists,
    V2Album(album_v2::AlbumV2List),
}

impl PartialEq for Screen {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

// =========================================================================================

impl App {
    pub fn new(_ctx: egui::Context) -> Self {
        let database = Database::load_dir("./").unwrap();

        Self {
            _ctx,
            database,
            screen: Screen::Index,
        }
    }

    fn display_database_file(&self, file: &DatabaseFile, ui: &mut egui::Ui) {
        ui.heading("Header");
        ui.label(format!("Version = {}", file.database_version));
        ui.label(format!("Data Size = {}", file.data_size));
        ui.label(format!("Entries Len = {}", file.entries_len));

        ui.heading("Entries");

        let text_style = egui::TextStyle::Body;
        let row_height = ui.text_style_height(&text_style);

        egui::ScrollArea::vertical().show_rows(ui, row_height, file.entries.len(), |ui, range| {
            ui.take_available_width();

            egui::Grid::new("DatabaseGrid")
                .striped(true)
                .num_columns(5)
                .show(ui, |ui| {
                    ui.label("#");
                    ui.label("Byte Offset");
                    ui.label("Data Length");
                    ui.label("Master Index");

                    ui.add_sized(
                        egui::vec2(ui.available_width(), row_height),
                        egui::Label::new("Data").halign(egui::Align::LEFT),
                    );

                    ui.end_row();

                    let range_start = range.start;
                    file.entries
                        .get(range)
                        .unwrap()
                        .into_iter()
                        .enumerate()
                        .for_each(|(index, entry)| {
                            ui.label(format!("{}", index + range_start));
                            ui.label(format!("{}", entry.byte_offset));
                            ui.label(format!("{}", entry.data_length));
                            ui.label(format!("{}", entry.master_index));
                            ui.label(format!("{}", entry.data));

                            ui.end_row();
                        });
                });
        });
    }

    fn display_index(&mut self, ui: &mut egui::Ui) {
        ui.heading("Header");

        ui.label(format!(
            "database_version = {:#x}",
            self.database.index.database_version
        ));

        // println!("{:#02x}", 10);
        ui.label(format!("data_size = {}", self.database.index.data_size));
        ui.label(format!("entries_len = {}", self.database.index.entries_len));
        ui.label(format!("serial = {}", self.database.index.serial));
        ui.label(format!("commit_id = {}", self.database.index.commit_id));
        ui.label(format!("dirty = {}", self.database.index.dirty));

        ui.heading("Entries");

        let text_style = egui::TextStyle::Body;
        let row_height = ui.text_style_height(&text_style);

        egui::ScrollArea::vertical().show_rows(
            ui,
            row_height,
            self.database.index.entries.len(),
            |ui, range| {
                egui::Grid::new("DatabaseGrid")
                    .striped(true)
                    .show(ui, |ui| {
                        ui.label("#");
                        ui.label("Inspect");
                        ui.label("Artist");
                        ui.label("Album");
                        ui.label("Genre");
                        ui.label("Title");
                        ui.label("Filename");
                        ui.label("Composer");
                        ui.label("Comment");
                        ui.label("Albumn_artist");
                        ui.label("Grouping");
                        ui.label("Year");
                        ui.label("Disc_number");
                        ui.label("Track_number");
                        ui.label("Canonical_artist");
                        ui.label("Bitrate");
                        ui.label("Length");
                        ui.label("Play_count");
                        ui.label("Rating");
                        ui.label("Playtime");
                        ui.label("Last_played");
                        ui.label("Commit_id");
                        ui.label("mtime");
                        ui.label("Last_elapsed");
                        ui.label("Last_offset");
                        ui.label("flags");

                        ui.end_row();

                        let range_start = range.start;

                        self.database
                            .index
                            .entries
                            .get(range)
                            .unwrap()
                            .into_iter()
                            .enumerate()
                            .for_each(|(index, entry)| {
                                ui.label(format!("{}", index + range_start));

                                if ui.button("Inspect").clicked() {
                                    self.screen = Screen::Inspector(
                                        Inspector::from_database_entry(&self.database, entry),
                                    );
                                }

                                ui.label(format!("{}", entry.artist));
                                ui.label(format!("{}", entry.album));
                                ui.label(format!("{}", entry.genre));
                                ui.label(format!("{}", entry.title));
                                ui.label(format!("{}", entry.filename));
                                ui.label(format!("{}", entry.composer));
                                ui.label(format!("{}", entry.comment));
                                ui.label(format!("{}", entry.album_artist));
                                ui.label(format!("{}", entry.grouping));
                                ui.label(format!("{}", entry.year));
                                ui.label(format!("{}", entry.disc_number));
                                ui.label(format!("{}", entry.track_number));
                                ui.label(format!("{}", entry.canonical_artist));
                                ui.label(format!("{}", entry.bitrate));
                                ui.label(format!("{}", entry.length));
                                ui.label(format!("{}", entry.play_count));
                                ui.label(format!("{}", entry.rating));
                                ui.label(format!("{}", entry.playtime));
                                ui.label(format!("{}", entry.last_played));
                                ui.label(format!("{}", entry.commit_id));
                                ui.label(format!("{}", entry.mtime));
                                ui.label(format!("{}", entry.last_elapsed));
                                ui.label(format!("{}", entry.last_offset));
                                ui.label(format!("{}", entry.flags.bits()));

                                ui.end_row();
                            });
                    });
            },
        );
    }

    fn display_inspector(inspector: &Inspector, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(format!("Artist: {}", inspector.artist));
            ui.label(format!("album: {}", inspector.album));
            ui.label(format!("genre: {}", inspector.genre));
            ui.label(format!("title: {}", inspector.title));
            ui.label(format!("filename: {}", inspector.filename));
            ui.label(format!("composer: {}", inspector.composer));
            ui.label(format!("comment: {}", inspector.comment));
            ui.label(format!("album_artist: {}", inspector.album_artist));
            ui.label(format!("grouping: {}", inspector.grouping));
            ui.label(format!("canonical_artist: {}", inspector.canonical_artist));
            ui.label(format!("year: {}", inspector.year));
            ui.label(format!("disc_number: {}", inspector.disc_number));
            ui.label(format!("track_number: {}", inspector.track_number));
            ui.label(format!("bitrate: {}", inspector.bitrate));
            ui.label(format!("length: {}", inspector.length));
            ui.label(format!("play_count: {}", inspector.play_count));
            ui.label(format!("rating: {}", inspector.rating));
            ui.label(format!("playtime: {}", inspector.playtime));
            ui.label(format!("last_played: {}", inspector.last_played));
            ui.label(format!("commit_id: {}", inspector.commit_id));
            ui.label(format!("mtime: {}", inspector.mtime));
            ui.label(format!("last_elapsed: {}", inspector.last_elapsed));
            ui.label(format!("last_offset: {}", inspector.last_offset));
            ui.label(format!("flags: {}", inspector.flags.bits()));
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::Grid::new("HeaderBarGrid").show(ui, |ui| {
                ui.label("Debug Menus:");

                ui.horizontal(|ui| {
                    ui.group(|ui| {
                        ui.selectable_value(&mut self.screen, Screen::Index, "Index");
                        ui.selectable_value(&mut self.screen, Screen::Artists, "Artists");
                        ui.selectable_value(&mut self.screen, Screen::Album, "Album");
                        ui.selectable_value(&mut self.screen, Screen::Genre, "Genre");
                        ui.selectable_value(&mut self.screen, Screen::Title, "Title");
                        ui.selectable_value(&mut self.screen, Screen::Filename, "Filename");
                        ui.selectable_value(&mut self.screen, Screen::Composer, "Composer");
                        ui.selectable_value(&mut self.screen, Screen::Comment, "Comment");
                        ui.selectable_value(&mut self.screen, Screen::AlbumArtist, "AlbumArtist");
                        ui.selectable_value(&mut self.screen, Screen::Grouping, "Grouping");
                        ui.selectable_value(
                            &mut self.screen,
                            Screen::CanonicalArtist,
                            "CanonicalArtist",
                        );

                        if matches!(&self.screen, Screen::Inspector(_)) {
                            ui.add_space(10.);
                            ui.add(egui::Button::selectable(true, "Inspector"));
                        }
                    });
                });
                ui.end_row();

                ui.label("V2 Menus:");
                ui.horizontal(|ui| {
                    ui.group(|ui| {
                        ui.selectable_value(&mut self.screen, Screen::V2Artists, "Artists v2");
                        // ui.selectable_value(&mut self.screen, Screen::V2Albumn, "Albumn v2");

                        let album_btn = egui::Button::selectable(
                            matches!(&self.screen, Screen::V2Album(_)),
                            "Album V2",
                        );

                        if album_btn.ui(ui).clicked() {
                            self.screen =
                                Screen::V2Album(album_v2::AlbumV2List::new(&self.database));
                        }
                    });
                });
            });

            ui.group(|ui| match &mut self.screen {
                Screen::Index => self.display_index(ui),
                Screen::Inspector(inspector) => Self::display_inspector(inspector, ui),

                Screen::Artists => self.display_database_file(&self.database.artists, ui),
                Screen::Album => self.display_database_file(&self.database.album, ui),
                Screen::Genre => self.display_database_file(&self.database.genre, ui),
                Screen::Title => self.display_database_file(&self.database.title, ui),
                Screen::Filename => self.display_database_file(&self.database.filename, ui),
                Screen::Composer => self.display_database_file(&self.database.composer, ui),
                Screen::Comment => self.display_database_file(&self.database.comment, ui),
                Screen::AlbumArtist => self.display_database_file(&self.database.album_artist, ui),
                Screen::Grouping => self.display_database_file(&self.database.grouping, ui),
                Screen::CanonicalArtist => {
                    self.display_database_file(&self.database.canonical_artist, ui)
                }

                Screen::V2Artists => {}
                Screen::V2Album(album_v2_list) => album_v2_list.ui(&self.database, ui),
            });
        });
    }
}

// =========================================================================================

struct Inspector {
    artist: String,
    album: String,
    genre: String,
    title: String,
    filename: String,
    composer: String,
    comment: String,
    album_artist: String,
    grouping: String,
    canonical_artist: String,

    year: u32,
    disc_number: u32,
    track_number: u32,
    bitrate: u32,
    /// In milliseconds
    length: u32,
    play_count: u32,
    rating: u32,
    playtime: u32,
    last_played: u32,
    commit_id: u32,
    /// See link above
    mtime: u32,
    /// Elapsed time of last playback for automatic resume
    last_elapsed: u32,
    /// Last offset into the file for automatic resume
    last_offset: u32,
    /// See link above
    flags: DatabaseIndexEntryFlags,
}

impl Inspector {
    pub fn from_database_entry(database: &Database, index_entry: &DatabaseIndexEntry) -> Self {
        let DatabaseIndexEntry {
            artist,
            album,
            genre,
            title,
            filename,
            composer,
            comment,
            album_artist: albumn_artist,
            grouping,
            year,
            disc_number,
            track_number,
            canonical_artist,
            bitrate,
            length,
            play_count,
            rating,
            playtime,
            last_played,
            commit_id,
            mtime,
            last_elapsed,
            last_offset,
            flags,
        } = *index_entry;

        let find_offset = |database: &DatabaseFile, offset: u32| {
            let val = database
                .entries
                .iter()
                .find(|entry| entry.byte_offset == offset);

            val.map(|val| val.data.clone()).unwrap_or_default()
        };

        let artist = find_offset(&database.artists, artist);
        let album = find_offset(&database.album, album);
        let genre = find_offset(&database.genre, genre);
        let title = find_offset(&database.title, title);
        let filename = find_offset(&database.filename, filename);
        let composer = find_offset(&database.composer, composer);
        let comment = find_offset(&database.comment, comment);
        let album_artist = find_offset(&database.album_artist, albumn_artist);
        let grouping = find_offset(&database.grouping, grouping);
        let canonical_artist = find_offset(&database.canonical_artist, canonical_artist);

        Self {
            artist,
            album,
            genre,
            title,
            filename,
            composer,
            comment,
            album_artist,
            grouping,
            canonical_artist,

            year,
            disc_number,
            track_number,
            bitrate,
            length,
            play_count,
            rating,
            playtime,
            last_played,
            commit_id,
            mtime,
            last_elapsed,
            last_offset,
            flags,
        }
    }
}

// =========================================================================================
