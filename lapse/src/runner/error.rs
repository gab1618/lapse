#[derive(thiserror::Error, Debug)]
pub enum RunnerError {
  #[error("Could not execute section: section not executable")]
  UnexecutableSection,
}
