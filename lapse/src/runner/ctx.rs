use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

use crate::{
  runner::{ExecutionResult, runtime::hooks::Event},
  section::Section,
};

#[derive(Clone)]
pub enum RuntimeExecutionCtx {
  PreEvaluation(String),
  PreParsing(String),
  PreExecution(Section),
  PostExecution(ExecutionResult),
}

impl IntoLua for RuntimeExecutionCtx {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    match self {
      RuntimeExecutionCtx::PreEvaluation(content) => {
        table.set("stage", "pre-evaluation")?;
        table.set("payload", content)?;
      }
      RuntimeExecutionCtx::PreParsing(content) => {
        table.set("stage", "pre-parsing")?;
        table.set("payload", content)?;
      }
      RuntimeExecutionCtx::PreExecution(section) => {
        table.set("stage", "pre-execution")?;
        table.set("payload", section)?;
      }
      RuntimeExecutionCtx::PostExecution(result) => {
        table.set("stage", "post-execution")?;
        table.set("payload", result)?;
      }
    }

    Ok(Value::Table(table))
  }
}

impl FromLua for RuntimeExecutionCtx {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let stage = table.get::<String>("stage")?;

    match stage.as_str() {
      "pre-evaluation" => {
        let payload = table.get("payload")?;
        Ok(Self::PreEvaluation(payload))
      }
      "pre-parsing" => {
        let payload = table.get("payload")?;
        Ok(Self::PreParsing(payload))
      }
      "pre-execution" => {
        let payload = table.get("payload")?;
        Ok(Self::PreExecution(payload))
      }
      "post-execution" => {
        let payload = table.get("payload")?;
        Ok(Self::PostExecution(payload))
      }
      stage => Err(RuntimeError(format!("Invalid execution stage: {stage}"))),
    }
  }
}

impl RuntimeExecutionCtx {
  pub fn as_event(&self) -> Event {
    match self {
      RuntimeExecutionCtx::PreEvaluation(_) => Event::PreEvaluation,
      RuntimeExecutionCtx::PreParsing(_) => Event::PreParsing,
      RuntimeExecutionCtx::PreExecution(_) => Event::PreExecution,
      RuntimeExecutionCtx::PostExecution(_) => Event::PostExecution,
    }
  }
}
