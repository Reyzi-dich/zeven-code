use gtk4 as gtk;

use gtk::prelude::*;
use sourceview5::prelude::*;

use gtk4::{ Application, ApplicationWindow, CssProvider };
use sourceview5::{ Buffer, View, LanguageManager, StyleSchemeManager };

const ZEVEN_CODE_APP_ID: &'static str = "org.zeven.code";
const DEFAULT_CSS: &'static str = "
  window { 
    background-color: rgba(0, 0, 0, 0);
  }

  textview {
    font-family: \"JetBrains Mono\";
    font-size: 14px;
  }
";

fn main() {
  let app = Application::builder()
    .application_id(ZEVEN_CODE_APP_ID)
    .build();

  app.connect_activate(|app| {
    let language_manager = LanguageManager::new();
    let rust_lang = language_manager.language("rust");

    let buffer = Buffer::with_language(rust_lang.as_ref().unwrap());

    let scheme_manager = StyleSchemeManager::new();
    if let Some(scheme) = scheme_manager.scheme("solarized-dark") {
      buffer.set_style_scheme(Some(&scheme));
    }

    let view = View::with_buffer(&buffer);
    view.set_show_line_numbers(true);
    view.set_monospace(true);
    view.set_highlight_current_line(true);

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
      .child(&view)
      .build();

    window.present();
  });

  app.run();
}
