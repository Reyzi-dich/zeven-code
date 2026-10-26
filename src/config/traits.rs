pub trait Validatable {
  type Error;

  fn is_valid(&self) -> Result<(), Self::Error>;
}