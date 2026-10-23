use gtk4 as gtk;

use gtk::prelude::*;
use sourceview5::prelude::*;

use gtk4::{
  Application,
  ApplicationWindow,
  ListView,
  Paned,
  Box,
  ScrolledWindow,
  CssProvider,
  Orientation,
  PolicyType,
  SelectionModel,
  ListItemFactory
};

use sourceview5::{
  Buffer,
  View,
  LanguageManager,
  StyleSchemeManager
};

const ZEVEN_CODE_APP_ID: &'static str = "org.zeven.code";
const DEFAULT_CSS:       &'static str = "
  window { 
    background-color: rgba(20, 20, 20, 1);
  }

  textview {
    font-family: \"JetBrains Mono\";
    font-size: 14px;
  }
";

fn build_editor() -> ScrolledWindow {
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

  let scroll = ScrolledWindow::builder()
    .child(&view)
    .hscrollbar_policy(PolicyType::Automatic) // Показываем горизонтальный скролл при необходимости
    .vscrollbar_policy(PolicyType::Automatic) // Показываем вертикальный скролл при необходимости
    .overlay_scrolling(false)                 // выключаем авто-скрытие, делаем скроллбары постоянными и жирными
    .build();

  scroll
}

fn build_file_manager() -> ListView {
  let model:   Option<SelectionModel> = None;
  let factory: Option<ListItemFactory> = None;

  let list_view = ListView::new(model, factory);

  list_view.set_size_request(10, -1);

  list_view
}

fn build_paned() -> Paned {
  let paned = Paned::new(Orientation::Horizontal);

  let left  = Some(build_file_manager());
  let right = Some(build_editor());

  paned.set_start_child(left.as_ref());
  paned.set_end_child(right.as_ref());

  paned
}

fn build_main_screen() -> Box {
  let main = Box::new(Orientation::Vertical, 0);

  let paned = build_paned();
  paned.set_vexpand(true);

  main.append(&paned);

  main
}

fn main() {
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

  app.run();
}
