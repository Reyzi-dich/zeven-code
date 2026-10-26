use std::cell::{ RefCell, Ref };
use std::rc::{ Rc };

use gtk4 as gtk;

use gtk::{ CssProvider, ApplicationWindow };
use gtk::gdk; 
use gtk::glib::{
  clone::Downgrade,
  WeakRef
};

use crate::config::{ Config };

pub struct AppContext(Rc<Inner>);

struct Inner {
  state:        RefCell<AppState>,
  css_provider: CssProvider,
  window:       WeakRef<ApplicationWindow>
}

pub struct AppState {
  pub config: Config
}

impl Default for AppState {
  fn default() -> Self {
    let config = Config::default();
    
    Self {
      config
    }
  }
}

impl Clone for AppContext {
  fn clone(&self) -> Self { Self(Rc::clone(&self.0)) }
}

impl AppContext {
  pub fn new(window: &ApplicationWindow) -> Self {    
    let window = window.downgrade();

    let css_provider = CssProvider::new();

    gtk4::style_context_add_provider_for_display(
      &gdk::Display::default().expect("no display"),
      &css_provider,
      gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let state = RefCell::new(AppState::default());

    let app_context = Self(Rc::new(Inner {
      state,
      css_provider,
      window
    }));

    app_context.apply_theme();

    app_context
  }

  pub fn apply_theme(&self) {
    let css = self.0.state.borrow().config.theme.to_css();
    self.0.css_provider.load_from_data(&css.to_string());
  }

  pub fn state(&self) -> Ref<'_, AppState> {
    self.0.state.borrow()
  }

  pub fn try_update_config<F, E>(&self, f: F) -> Result<(), E>
  where
    F: FnOnce(&mut Config) -> Result<(), E>
  {
    let mut state = self.0.state.borrow_mut();
    f(&mut state.config)
  }
}
