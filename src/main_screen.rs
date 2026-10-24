use gtk4 as gtk;

use gtk::prelude::*;

use gtk4::{
  Paned,
  Box,
  Orientation,
};

use super::editor::{ build_editor };
use super::file_tree::{ build_project_file_tree };

fn build_paned() -> Paned {
  let paned = Paned::new(Orientation::Horizontal);

  let left  = Some(build_project_file_tree());
  let right = Some(build_editor());

  paned.set_start_child(left.as_ref());
  paned.set_end_child(right.as_ref());

  paned
}

pub fn build_main_screen() -> Box {
  let main = Box::new(Orientation::Vertical, 0);

  let paned = build_paned();
  paned.set_vexpand(true);

  main.append(&paned);

  main
}
