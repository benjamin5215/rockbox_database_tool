use eframe::egui;

use crate::database::{Database, DatabaseFile};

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

pub struct App {
    _ctx: egui::Context,
    database: Database,
    screen: Screen,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Screen {
    Index,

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
}

impl App {
    pub fn new(_ctx: egui::Context) -> Self {
        let database = Database::load_dir("./data").unwrap();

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

        // egui::ScrollArea::vertical().show_rows(ui, row_height, file.entries.len(), |ui, range| {
        //     egui::Grid::new("DatabaseGrid")
        //         .striped(true)
        //         .show(ui, |ui| {
        //             ui.label("Byte Offset");
        //             ui.label("Data Length");
        //             ui.label("Master Index");
        //             ui.label("Data");
        //             ui.end_row();

        //             // file.entries.iter().for_each(|entry| {
        //             //     ui.label(format!("{}", entry.byte_offset));
        //             //     ui.label(format!("{}", entry.data_length));
        //             //     ui.label(format!("{}", entry.master_index));
        //             //     ui.label(format!("{}", entry.data));

        //             //     ui.end_row();
        //             // });

        //             file.entries
        //                 .get(range)
        //                 .unwrap()
        //                 .into_iter()
        //                 .for_each(|entry| {
        //                     ui.label(format!("{}", entry.byte_offset));
        //                     ui.label(format!("{}", entry.data_length));
        //                     ui.label(format!("{}", entry.master_index));
        //                     ui.label(format!("{}", entry.data));

        //                     ui.end_row();
        //                 });
        //         });
        // });

        egui::ScrollArea::vertical().show_rows(ui, row_height, file.entries.len(), |ui, range| {
            egui::Grid::new("DatabaseGrid")
                .striped(true)
                .start_row(range.start)
                .show(ui, |ui| {
                    ui.label("Byte Offset");
                    ui.label("Data Length");
                    ui.label("Master Index");
                    ui.label("Data");
                    ui.end_row();

                    // file.entries.iter().for_each(|entry| {
                    //     ui.label(format!("{}", entry.byte_offset));
                    //     ui.label(format!("{}", entry.data_length));
                    //     ui.label(format!("{}", entry.master_index));
                    //     ui.label(format!("{}", entry.data));

                    //     ui.end_row();
                    // });

                    file.entries
                        .get(range)
                        .unwrap()
                        .into_iter()
                        .for_each(|entry| {
                            ui.label(format!("{}", entry.byte_offset));
                            ui.label(format!("{}", entry.data_length));
                            ui.label(format!("{}", entry.master_index));
                            ui.label(format!("{}", entry.data));

                            ui.end_row();
                        });
                });
        });
    }

    fn display_index(&self, ui: &mut egui::Ui) {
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
                //     },
                // );

                // egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("DatabaseGrid")
                    .striped(true)
                    .show(ui, |ui| {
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

                        self.database
                            .index
                            .entries
                            .get(range)
                            .unwrap()
                            .into_iter()
                            .for_each(|entry| {
                                // });
                                // self.database.index.entries.iter().for_each(|entry| {
                                ui.label(format!("{}", entry.artist));
                                ui.label(format!("{}", entry.album));
                                ui.label(format!("{}", entry.genre));
                                ui.label(format!("{}", entry.title));
                                ui.label(format!("{}", entry.filename));
                                ui.label(format!("{}", entry.composer));
                                ui.label(format!("{}", entry.comment));
                                ui.label(format!("{}", entry.albumn_artist));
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
                                ui.label(format!("{}", entry.flags));

                                ui.end_row();
                            });
                    });
            },
        );
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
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
                ui.selectable_value(&mut self.screen, Screen::CanonicalArtist, "CanonicalArtist");
            });

            ui.group(|ui| match self.screen {
                Screen::Index => self.display_index(ui),

                Screen::Artists => self.display_database_file(&self.database.artists, ui),
                Screen::Album => self.display_database_file(&self.database.albumn, ui),
                Screen::Genre => self.display_database_file(&self.database.genre, ui),
                Screen::Title => self.display_database_file(&self.database.title, ui),
                Screen::Filename => self.display_database_file(&self.database.filename, ui),
                Screen::Composer => self.display_database_file(&self.database.composer, ui),
                Screen::Comment => self.display_database_file(&self.database.comment, ui),
                Screen::AlbumArtist => self.display_database_file(&self.database.albumn_artist, ui),
                Screen::Grouping => self.display_database_file(&self.database.grouping, ui),
                Screen::CanonicalArtist => {
                    self.display_database_file(&self.database.canonical_artist, ui)
                }
            });
        });
    }
}
