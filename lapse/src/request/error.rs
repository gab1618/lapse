#[derive(Debug, thiserror::Error)]
pub enum RequestError {
  #[error("Could not read request file: {0}")]
  ReadRequestFile(#[source] std::io::Error),
  #[error("Could not parse method: {0}")]
  ParseMethod(#[source] http::method::InvalidMethod),
  #[error("Could not parse Url")]
  ParseUrl,
  #[error("Could not execute request: {0}")]
  ExecuteRequest(#[source] reqwest::Error),
  #[error("Could not get response body: {0}")]
  GetResponseBody(#[source] reqwest::Error),
  #[error("Could not convert header into string: {0}")]
  HeaderToStr(#[source] http::header::ToStrError),
  #[error("Could not resolve http line")]
  ResolveHttpLine,
  #[error("Could not parse header")]
  ParseHeader,
  #[error("Could not add file")]
  AddFile,
  #[error("Could not create request client: {0}")]
  CreateClient(#[source] reqwest::Error),
}
