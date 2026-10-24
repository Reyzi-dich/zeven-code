use gtk4 as gtk;

use gtk::prelude::*;

use gtk4::{
  Application,
  ApplicationWindow,
  CssProvider,
};

use super::main_screen::{ build_main_screen };

const ZEVEN_CODE_APP_ID: &'static str = "org.zeven.code";
pub const CSS_TEMPLATE:      &'static str = include_str!("css_template.css");

pub fn build_app() -> Application {
  let app = Application::builder()
    .application_id(ZEVEN_CODE_APP_ID)
    .build();

  app.connect_activate(|app| {
    let main = build_main_screen();

    let provider = CssProvider::new();
    provider.load_from_data(CSS_TEMPLATE);
    gtk4::style_context_add_provider_for_display(
      &gtk4::gdk::Display::default().expect("Error initializing GdkDisplay"),
      &provider,
      gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let window = ApplicationWindow::builder()
      .application(app)
      .default_width(1000)
      .default_height(700)
      .child(&main)
      .build();

    window.present();
  });

  app
}


