use std::fmt;
use std::sync::OnceLock;

use regex::Regex;

use crate::config::traits::Validatable;

/*
  ? Почему цвета указываются в строке?
  ! Сводобный формат указания, gtk позволяет использовать:
    - rgb/rgba
    - hex
    так удобнее и гибче чем числа по отдельности.
*/
#[derive(Debug, Clone, PartialEq)]
pub struct Color(String);

#[derive(Debug, Clone, PartialEq)]
pub struct Font(String);

#[derive(Debug, Clone, PartialEq)]
pub struct FontSize(u32);

#[derive(Debug, Clone, PartialEq)]
pub struct Css(String);

// -- Displays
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

// -- Constructors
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

impl Css {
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

// -- Validatables
impl Validatable for Color {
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
