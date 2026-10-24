mod app;
mod editor;
mod file_tree;
mod main_screen;

use gtk4 as gtk;

use gtk::prelude::*;

use app::{ build_app };

fn main() {
  let app = build_app();

  app.run();
}
