use super::theme::{ Theme };

pub struct Config {
  pub theme: Theme
}

impl Default for Config {
  fn default() -> Self {
    let theme = Theme::default();

    Self {
      theme
    }
  }
}
