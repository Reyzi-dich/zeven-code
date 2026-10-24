use gtk4 as gtk;

use gtk::prelude::*;

use gtk4::{
  ListView,
  SelectionModel,
  ListItemFactory
};

pub fn build_project_file_tree() -> ListView {
  let model:   Option<SelectionModel>  = None;
  let factory: Option<ListItemFactory> = None;

  let list_view = ListView::new(model, factory);

  list_view.set_size_request(10, -1);

  list_view
}
