#[derive(thiserror::Error, Debug)]
pub enum SectionParsingError {
  #[error("Could not parse section: {0}")]
  ParseSection(String),
}
