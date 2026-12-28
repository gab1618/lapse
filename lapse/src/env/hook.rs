/// The events follow this order:
/// evaluation -> parsing -> execution
#[cfg_attr(test, derive(Debug))]
#[derive(serde::Deserialize, serde::Serialize, Hash, PartialEq, Eq)]
pub enum Event {
  #[serde(rename = "pre-evaluation")]
  PreEvaluation,
  #[serde(rename = "post-evaluation")]
  PostEvaluation,
  #[serde(rename = "post-parsing")]
  PostParsing,
  #[serde(rename = "pre-execution")]
  PreExecution,
  #[serde(rename = "post-execution")]
  PostExecution,
}

#[cfg_attr(test, derive(PartialEq, Debug))]
#[derive(serde::Deserialize, serde::Serialize)]
pub struct HookEntry {
  pub enabled: bool,
  pub scripts: Vec<String>,
}
