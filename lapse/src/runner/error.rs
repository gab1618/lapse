#[derive(thiserror::Error, Debug)]
pub enum RunnerError {
  #[error("Could not execute section: section not executable")]
  UnexecutableSection,
  #[error("Could not execute document: no executable section found")]
  NoExecutableSection,
  #[error("Could not read request file: {0}")]
  ReadRequestFile(#[source] std::io::Error),
  #[error("Could not execute request: {0}")]
  ExecuteRequest(#[source] reqwest::Error),
  #[error("Could not get response body: {0}")]
  GetResponseBody(#[source] reqwest::Error),
  #[error("Could not convert header into string: {0}")]
  HeaderToStr(#[source] http::header::ToStrError),
  #[error("Could not resolve http line")]
  ResolveHttpLine,
  #[error("Could not add file")]
  AddFile,
  #[error("Could not create request client: {0}")]
  CreateClient(#[source] reqwest::Error),
  #[error("Could not read script: {0}")]
  ReadScriptFile(#[source] std::io::Error),
  #[error("Could not convert runtime payload: incompatible type")]
  IncompatiblePayload,
  #[error("No script named {0} found")]
  NoScript(String),
}
