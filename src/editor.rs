use gtk4 as gtk;

use gtk::prelude::*;
use sourceview5::prelude::*;

use gtk4::{
  ScrolledWindow,
  PolicyType,
};

use sourceview5::{
  Buffer,
  View,
  GutterRendererText,
  LanguageManager,
  StyleSchemeManager
};

pub fn build_editor() -> ScrolledWindow {
  let language_manager = LanguageManager::new();
  let rust_lang = language_manager.language("rust");

  let buffer = Buffer::with_language(rust_lang.as_ref().unwrap());

  let scheme_manager = StyleSchemeManager::new();
  if let Some(scheme) = scheme_manager.scheme("solarized-dark") {
    buffer.set_style_scheme(Some(&scheme));
  }

  let view = View::with_buffer(&buffer);
  view.set_monospace(true);
  view.set_highlight_current_line(true);
  view.set_show_line_numbers(false);


  let renderer = GutterRendererText::new();
  renderer.set_xalign(1.0); // прижать к правому краю
  renderer.set_xpad(6);     // небольшой отступ от кода

  renderer.connect_query_data(|r, _start, line| {
      let n = line + 1;
      r.set_text(&format!("{n:>4}"));
  });

  let gutter = ViewExt::gutter(&view, gtk::TextWindowType::Left);
  gutter.insert(&renderer, 0);


  let scroll = ScrolledWindow::builder()
    .child(&view)
    .hscrollbar_policy(PolicyType::Automatic) // Показываем горизонтальный скролл при необходимости
    .vscrollbar_policy(PolicyType::Automatic) // Показываем вертикальный скролл при необходимости
    .overlay_scrolling(true)                 // выключаем авто-скрытие, делаем скроллбары постоянными и жирными
    .build();

  scroll
}



