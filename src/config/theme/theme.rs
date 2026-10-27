use crate::config::traits::Validatable;

use super::{
  Color,
  Font,
  FontSize,
  Css,
  ThemeError
};

const CSS_TEMPLATE:  &'static str = include_str!("css_template.css");

#[derive(Debug, Clone, PartialEq)]
pub enum EditorTheme {
  Name(String)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
  background_color: Color,
  accent_color:     Color,
  font_family:      Font,
  font_size:        FontSize,
  editor_theme:     EditorTheme
}

impl Validatable for Theme {
  type Error = ThemeError;

  fn is_valid(&self) -> Result<(), Self::Error> {
    if self.background_color.is_valid().is_err() {
      return Err(ThemeError::ValidationError(self.background_color.to_string()))
    }

    if self.accent_color.is_valid().is_err() {
      return Err(ThemeError::ValidationError(self.accent_color.to_string()))
    }

    Ok(())
  }
}

impl Theme {
  pub fn new(
    background_color: Color,
    accent_color:     Color,
    font_family:      Font,
    font_size:        FontSize,
    editor_theme:     EditorTheme
  ) -> Result<Self, ThemeError> {
    let theme = Self {
      background_color,
      accent_color,
      font_family,
      font_size,
      editor_theme
    };

    theme.is_valid()?;

    Ok(theme)
  }

  pub fn to_css(&self) -> Css {
    let template = CSS_TEMPLATE;
    let prefix = format!("
    window {{
      --window-background-color: {}; 
      --editor-font-family: {};
      --editor-font-size: {};
    }}",
      self.background_color,
      self.font_family,
      self.font_size
    );

    Css::new(format!("{prefix}{template}"))
  }
}

impl Default for Theme {
  fn default() -> Self {
    Self {
      background_color: Color::new("rgb(20, 20, 20)"),
      accent_color:     Color::new("rgb(255, 180, 60)"),
      font_family:      Font::new("JetBrains Mono"),
      font_size:        FontSize::new(14),
      editor_theme:     EditorTheme::Name("cobalt".to_string())
    }
  }
}
