#[derive(thiserror::Error, Debug)]
pub enum SectionParsingError {
  #[error("Could not parse section: {0}")]
  ParseSection(String),
  #[error("Could not parse document: {0}")]
  ParseDocument(String),
}
