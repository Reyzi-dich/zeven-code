use std::sync::OnceLock;
use std::fmt;

use regex::Regex;

use super::traits::Validatble;

const CSS_TEMPLATE:  &'static str = include_str!("../css_template.css");

/*
  ? Почему цвета указываются в строке?
  ! Сводобный формат указания, gtk позволяет использовать:
    - rgb/rgba
    - hex
    так удобнее и гибче чем числа по отдельности.
*/
#[derive(Debug, Clone)]
pub struct Color(String);

#[derive(Debug, Clone)]
pub struct Font(String);

#[derive(Debug, Clone)]
pub struct FontSize(u32);

#[derive(Debug, Clone)]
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

impl Color {
  pub fn new(string: impl Into<String>) -> Self {
    let string = string.into().trim().to_owned();
    Self(string)
  }
}

impl Font {
  pub fn new(string: impl Into<String>) -> Self {
    let string = string.into().trim().to_owned();
    Self(string)
  }
}

impl FontSize {
  pub fn new(size: u32) -> Self {
    Self(size)
  }
}

#[derive(Debug, Clone)]
pub enum EditorTheme {
  Name(String)
}

#[derive(Debug, Clone)]
pub struct Theme {
  background_color: Color,
  accent_color:     Color,
  font_family:      Font,
  font_size:        FontSize,
  editor_theme:     EditorTheme
}

#[derive(Debug, PartialEq)]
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

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_color_validation_hex_valid() {
    // -- Корректные HEX-форматы
    let valid_cases = vec![
      "#ff00",
      "#fff",
      "#FFFF",
      "#ff0033",
      "#FF0033AA",
      "  #123456  "
    ];

    for case in valid_cases {
      let color = Color::new(case);
      assert!(
        color.is_valid().is_ok(),
        "The HEX color '{}' was expected to be valid",
        case
      );
    }
  }

  #[test]
  fn test_color_validation_rgb_valid() {
    // -- Корректные RGB/RGBA форматы
    let valid_cases = vec![
      "rgb(255, 0, 0)",
      "rgba(0, 255, 120, 0.5)",
      "rgb( 0 , 0 , 0 )",
      "rgba(255,255,255,1)"
    ];

    for case in valid_cases {
      let color = Color(case.to_string());
      assert!(
        color.is_valid().is_ok(),
        "RGB/RGBA color '{}' was expected to be valid",
        case
      );
    }
  }

  #[test]
  fn test_color_validation_invalid() {
    // -- Некорректные форматы
    let invalid_cases = vec![
      "not-a-color",
      "#gg0000",
      "rgb(255, abc, 0)",
      "random_string"
    ];

    for case in invalid_cases {
      let color = Color::new(case);
      assert!(
        color.is_valid().is_err(),
        "The string '{}' was expected to fail validation",
        case
      );
    }
  }

  #[test]
  fn test_theme_validation() {
    let valid_color   = Color::new("#ff0000");
    let invalid_color = Color::new("invalid-color");
    let font          = Font::new("Sans");
    let font_size     = FontSize::new(14);
    let editor_theme  = EditorTheme::Name("cobalt".to_string());

    // -- Тема с валидными цветами
    let valid_theme = Theme {
      background_color: valid_color.clone(),
      accent_color:     valid_color.clone(),
      font_family:      font.clone(),
      font_size:        font_size.clone(),
      editor_theme:     editor_theme.clone()
    };
    assert!(valid_theme.is_valid().is_ok());

    // -- Тема с невалидным background_color
    let invalid_bg_theme = Theme {
      background_color: invalid_color.clone(),
      accent_color:     valid_color.clone(),
      font_family:      font.clone(),
      font_size:        font_size.clone(),
      editor_theme:     editor_theme.clone()
    };
    assert_eq!(
      invalid_bg_theme.is_valid(),
      Err(ThemeError::InvalidBackgroundColor)
    );

    // -- Тема с невалидным accent_color
    let invalid_accent_theme = Theme {
      background_color: valid_color,
      accent_color:     invalid_color,
      font_family:      font,
      font_size:        font_size,
      editor_theme:     editor_theme
    };
    assert_eq!(
      invalid_accent_theme.is_valid(),
      Err(ThemeError::InvalidAccentColor)
    );
  }
}
