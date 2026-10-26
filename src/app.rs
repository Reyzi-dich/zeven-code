use gtk4 as gtk;

use gtk::prelude::*;

use gtk4::{
  Application,
  ApplicationWindow
};

use super::main_screen::{ build_main_screen };
use super::state::{ AppContext };

const ZEVEN_CODE_APP_ID: &'static str = "org.zeven.code";
pub const CSS_TEMPLATE:  &'static str = include_str!("css_template.css");

pub fn build_app() -> Application {
  let app = Application::builder()
    .application_id(ZEVEN_CODE_APP_ID)
    .build();

  app.connect_activate(|app| {
    let window = ApplicationWindow::builder()
      .application(app)
      .default_width(1000)
      .default_height(700)
      .build();

    let app_context = AppContext::new(&window);

    let main = build_main_screen();

    window.set_child(Some(&main));

    window.present();
  });

  app
}


