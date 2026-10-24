pub trait Validatble {
  type Error;

  fn is_valid(&self) -> Result<(), Self::Error>;
}