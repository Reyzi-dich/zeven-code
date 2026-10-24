use std::sync::OnceLock;
use std::fmt;

use regex::Regex;

use super::traits::Validatble;
use crate::app::CSS_TEMPLATE;

/*
  ? Почему цвета указываются в строке?
  ! Сводобный формат указания, gtk позволяет использовать:
    - rgb/rgba
    - hex
    так удобнее и гибче чем числа по отдельности.
*/
pub struct Color(String);
pub struct Font(String);
pub struct FontSize(u32);

pub struct Css(String);

impl fmt::Display for Color {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl fmt::Display for Font {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl fmt::Display for FontSize {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl fmt::Display for Css {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

pub enum EditorTheme {
  Path(String)
}

pub struct Theme {
  background_color: Color,
  accent_color:     Color,
  font_family:      Font,
  font_size:        FontSize,
  editor_theme:     EditorTheme
}

pub enum ThemeError {
  InvalidBackgroundColor,
  InvalidAccentColor
}

impl Validatble for Color {
  type Error = ();

  fn is_valid(&self) -> Result<(), Self::Error> {
    // -- Используем OnceLock чтобы 
    //    не перекомпилировать одни и теже регулярки заново
    static HEX_RE: OnceLock<Regex> = OnceLock::new();
    let hex_regex: &'static Regex = HEX_RE.get_or_init(|| {
      Regex::new(r"^#([A-Fa-f0-9]{3}|[A-Fa-f0-9]{4}|[A-Fa-f0-9]{6}|[A-Fa-f0-9]{8})$").unwrap()
    });

    static RGB_RE: OnceLock<Regex> = OnceLock::new();
    let rgb_regex: &'static Regex = RGB_RE.get_or_init(|| {
      Regex::new(r"^rgba?\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*(?:,\s*[\d.]+)?\s*\)$").unwrap()
    });

    // -- Убераем шелуху из строки
    let trimmed = self.0.trim();

    if hex_regex.is_match(trimmed) 
    || rgb_regex.is_match(trimmed) {
      Ok(())
    } else {
      Err(())
    }
  }
}

impl Validatble for Theme {
  type Error = ThemeError;

  fn is_valid(&self) -> Result<(), Self::Error> {
    if self.background_color.is_valid().is_err() {
      return Err(ThemeError::InvalidBackgroundColor)
    }

    if self.accent_color.is_valid().is_err() {
      return Err(ThemeError::InvalidAccentColor)
    }

    Ok(())
  }
}

impl Theme {
  fn new(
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

  fn to_css(&self) -> Css {
    let template = CSS_TEMPLATE;
    let prefix = format!("
    :root {{
      --window-backgound-color: {}; 
      --editor-font-family: {};
      --editor-font-size: {};
    }}",
      self.background_color,
      self.font_family,
      self.font_size
    );

    Css(format!("{prefix}{template}"))
  }
}
