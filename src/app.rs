use gtk4 as gtk;

use gtk::prelude::*;

use gtk4::{
  Application,
  ApplicationWindow,
  CssProvider,
};

use super::main_screen::{ build_main_screen };

const ZEVEN_CODE_APP_ID: &'static str = "org.zeven.code";
const DEFAULT_CSS:       &'static str = "
  window { 
    background-color: rgba(20, 20, 20, 1);
  }

  gutter {
    min-width: 48px;
  }

  textview {
    font-family: \"JetBrains Mono\";
    font-size: 14px;
  }
";

pub fn build_app() -> Application {
  let app = Application::builder()
    .application_id(ZEVEN_CODE_APP_ID)
    .build();

  app.connect_activate(|app| {
    let main = build_main_screen();

    let provider = CssProvider::new();
    provider.load_from_data(DEFAULT_CSS);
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


