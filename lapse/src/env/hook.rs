use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

/// The events follow this order:
/// evaluation -> parsing -> execution
#[cfg_attr(test, derive(Debug))]
#[derive(serde::Deserialize, serde::Serialize, Hash, PartialEq, Eq)]
pub enum Event {
  #[serde(rename = "pre-evaluation")]
  PreEvaluation,
  #[serde(rename = "pre-parsing")]
  PreParsing,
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

impl IntoLua for Event {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let as_str = match self {
      Self::PreEvaluation => "pre-evaluation",
      Self::PreParsing => "pre-parsing",
      Self::PreExecution => "pre-execution",
      Event::PostExecution => "post-execution",
    };

    Ok(Value::String(lua.create_string(as_str)?))
  }
}

impl FromLua for Event {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let name = value
      .as_string()
      .expect("TODO handle this error")
      .to_str()
      .expect("TODO handle this error")
      .to_string();

    match name.as_str() {
      "pre-evaluation" => Ok(Self::PreEvaluation),
      "pre-parsing" => Ok(Self::PreParsing),
      "pre-execution" => Ok(Self::PreExecution),
      "post-execution" => Ok(Self::PostExecution),
      evt => Err(RuntimeError(format!("Invalid value for stage: {}", evt))),
    }
  }
}
