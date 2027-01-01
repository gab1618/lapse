use std::{cell::RefCell, rc::Rc};

use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

use crate::{
  runner::{
    ExecutionResult, Runner,
    error::RunnerError,
    runtime::hooks::{Event, Hooks},
  },
  section::{Section, parsing::parse_document},
};

/// Is a state machine that executes from request evaluation to parsing. It acts like a state
/// machine so that it can let Lua hooks interact and modify the main flow on each step
pub struct RuntimeCtx {
  payload: RuntimeCtxPayload,
  hooks: Rc<RefCell<Hooks>>,
  runner: Runner,
}

#[derive(Clone)]
pub enum RuntimeCtxPayload {
  PreEvaluation(String),
  PreParsing(String),
  PreExecution(Section),
  PostExecution(ExecutionResult),
}

impl RuntimeCtx {
  pub fn new(payload: RuntimeCtxPayload, hooks: Rc<RefCell<Hooks>>, runner: Runner) -> Self {
    Self {
      payload,
      hooks,
      runner,
    }
  }
  async fn execute_hooks(&mut self, mut ctx: RuntimeCtxPayload) -> crate::Result<()> {
    let hooks = self.hooks.borrow();
    let found_hooks = hooks.get(&ctx.as_event());
    if let Some(hooks) = found_hooks {
      for hook in hooks {
        ctx = hook.call(ctx)?;
      }
    }
    drop(hooks);

    self.payload = ctx;

    Ok(())
  }
  pub async fn execute(&mut self) -> crate::Result<ExecutionResult> {
    self.execute_hooks(self.payload.clone()).await?;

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
        self
          .execute_hooks(RuntimeCtxPayload::PreParsing(resolved))
          .await?;
      }
      RuntimeCtxPayload::PreParsing(content) => {
        let parsed_sections = parse_document(content)?;

        let executable_section = parsed_sections
          .into_iter()
          .find(|section| section.is_executable())
          .ok_or(RunnerError::NoExecutableSection)?;

        self
          .execute_hooks(RuntimeCtxPayload::PreExecution(executable_section))
          .await?;
      }
      RuntimeCtxPayload::PreExecution(section) => {
        let result = section.execute().await?;
        self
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
