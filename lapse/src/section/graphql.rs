use std::collections::HashMap;

use crate::runner::value::Value;

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GraphQLRequest {
  pub url: String,
  pub query: String,
  pub variables: HashMap<String, Value>,
}
