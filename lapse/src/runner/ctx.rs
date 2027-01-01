use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

use crate::{
  runner::{ExecutionResult, Runner, error::RunnerError, runtime::hooks::Event},
  section::{Section, parsing::parse_document},
};

/// Is a state machine that executes from request evaluation to parsing. It acts like a state
/// machine so that it can let Lua hooks interact and modify the main flow on each step
pub struct RuntimeCtx {
  payload: RuntimeCtxPayload,
  runner: Runner,
}

#[derive(Clone)]
pub enum RuntimeCtxPayload {
  PreEvaluation(String),
  PreParsing(String),
  PreExecution(Section),
  PostExecution(ExecutionResult),
}

impl TryInto<String> for RuntimeCtxPayload {
  type Error = crate::Error;

  fn try_into(self) -> Result<String, Self::Error> {
    match self {
      RuntimeCtxPayload::PreEvaluation(content) => Ok(content),
      RuntimeCtxPayload::PreParsing(content) => Ok(content),
      _ => Err(RunnerError::UnexecutableSection.into()), // TODO: define a proper error variant
    }
  }
}
impl TryInto<Section> for RuntimeCtxPayload {
  type Error = crate::Error;

  fn try_into(self) -> Result<Section, Self::Error> {
    match self {
      RuntimeCtxPayload::PreExecution(section) => Ok(section),
      _ => Err(RunnerError::UnexecutableSection.into()), // TODO: define a proper error variant
    }
  }
}

impl TryInto<ExecutionResult> for RuntimeCtxPayload {
  type Error = crate::Error;

  fn try_into(self) -> Result<ExecutionResult, Self::Error> {
    match self {
      RuntimeCtxPayload::PostExecution(execution_result) => Ok(execution_result),
      _ => Err(RunnerError::UnexecutableSection.into()), // TODO: define a proper error variant
    }
  }
}

impl RuntimeCtx {
  pub fn new(payload: RuntimeCtxPayload, runner: Runner) -> Self {
    Self { payload, runner }
  }
  pub async fn execute(&mut self) -> crate::Result<ExecutionResult> {
    self.payload = self.runner.execute_hooks(self.payload.clone()).await?;

    loop {
      match &self.payload {
        RuntimeCtxPayload::PostExecution(execution_result) => {
          return Ok(execution_result.clone());
        }
        _ => self.next().await?,
      }
    }
  }

  /// Executes current execution context and then forwards to next stage, while also triggering the
  /// corresponding events
  async fn next(&mut self) -> crate::Result<()> {
    match &self.payload {
      RuntimeCtxPayload::PreEvaluation(content) => {
        let resolved = self.runner.eval(content)?;
        self.payload = self
          .runner
          .execute_hooks(RuntimeCtxPayload::PreParsing(resolved))
          .await?;
      }
      RuntimeCtxPayload::PreParsing(content) => {
        let parsed_sections = parse_document(content)?;

        let executable_section = parsed_sections
          .into_iter()
          .find(|section| section.is_executable())
          .ok_or(RunnerError::NoExecutableSection)?;

        self.payload = self
          .runner
          .execute_hooks(RuntimeCtxPayload::PreExecution(executable_section))
          .await?;
      }
      RuntimeCtxPayload::PreExecution(section) => {
        let result = section.execute().await?;
        self.payload = self
          .runner
          .execute_hooks(RuntimeCtxPayload::PostExecution(result))
          .await?;
      }
      RuntimeCtxPayload::PostExecution(_result) => {}
    }

    Ok(())
  }
}

impl IntoLua for RuntimeCtxPayload {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    match self {
      RuntimeCtxPayload::PreEvaluation(content) => {
        table.set("stage", "pre-evaluation")?;
        table.set("payload", content)?;
      }
      RuntimeCtxPayload::PreParsing(content) => {
        table.set("stage", "pre-parsing")?;
        table.set("payload", content)?;
      }
      RuntimeCtxPayload::PreExecution(section) => {
        table.set("stage", "pre-execution")?;
        table.set("payload", section)?;
      }
      RuntimeCtxPayload::PostExecution(result) => {
        table.set("stage", "post-execution")?;
        table.set("payload", result)?;
      }
    }

    Ok(Value::Table(table))
  }
}

impl FromLua for RuntimeCtxPayload {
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

impl RuntimeCtxPayload {
  pub fn as_event(&self) -> Event {
    match self {
      RuntimeCtxPayload::PreEvaluation(_) => Event::PreEvaluation,
      RuntimeCtxPayload::PreParsing(_) => Event::PreParsing,
      RuntimeCtxPayload::PreExecution(_) => Event::PreExecution,
      RuntimeCtxPayload::PostExecution(_) => Event::PostExecution,
    }
  }
}
