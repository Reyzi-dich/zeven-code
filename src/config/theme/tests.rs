use crate::config::traits::Validatable;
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
    let color = Color::new(case);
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
  let valid_theme = Theme::new(
    valid_color.clone(),
    valid_color.clone(),
    font.clone(),
    font_size.clone(),
    editor_theme.clone()
  );
  assert!(valid_theme.is_ok());

  // -- Тема с невалидным background_color
  let invalid_bg_theme = Theme::new(
    invalid_color.clone(),
    valid_color.clone(),
    font.clone(),
    font_size.clone(),
    editor_theme.clone()
  );
  assert_eq!(
    invalid_bg_theme,
    Err(ThemeError::ValidationError(invalid_color.to_string()))
  );

  // -- Тема с невалидным accent_color
  let invalid_accent_theme = Theme::new(
    valid_color,
    invalid_color.clone(),
    font,
    font_size,
    editor_theme
  );
  assert_eq!(
    invalid_accent_theme,
    Err(ThemeError::ValidationError(invalid_color.to_string()))
  );
}
