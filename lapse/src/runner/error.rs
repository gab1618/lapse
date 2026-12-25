#[derive(thiserror::Error, Debug)]
pub enum RunnerError {
  #[error("Could not execute section: section not executable")]
  UnexecutableSection,
  #[error("Could not execute document: no executable section found")]
  NoExecutableSection,
  #[error("Could not parse url: {0}")]
  ParseUrl(String),
}
