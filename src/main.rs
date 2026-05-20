// https://www.rockbox.org/wiki/TagcacheDBFormat

mod database;
mod gui;

fn main() {
    gui::run().unwrap();
}
