#[derive(thiserror::Error, Debug)]
pub enum SectionError {
  #[error("Could not parse section: {0}")]
  ParseSection(String),
  #[error("Could not parse document: {0}")]
  ParseDocument(String),
  #[error("Could not parse header")]
  ParseHeader,
  #[error("Could not parse url: {0}")]
  ParseUrl(String),
  #[error("Could not parse method: {0}")]
  ParseMethod(#[source] http::method::InvalidMethod),
}
