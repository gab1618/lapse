mod ctx;
pub mod error;
pub mod eval;
pub mod runtime;
pub mod script;
pub mod section;
pub mod value;

#[cfg(test)]
mod test;

use mlua::{Error::RuntimeError, FromLua, IntoLua, Lua, Value};

use std::{cell::RefCell, fmt::Display, fs, rc::Rc};

use crate::{
  Lapse,
  runner::{
    ctx::RuntimeExecutionCtx,
    runtime::{
      hooks::{Hooks, HooksApi},
      json::LapseJsonApi,
      lapse::LapseLuaApi,
    },
  },
  section::{Section, headers::SectionRequestHeaders},
};

#[derive(Clone)]
pub struct Runner {
  pub runtime: Lua,
  pub hooks: Rc<RefCell<Hooks>>,
  pub ctx: Option<RuntimeExecutionCtx>,
  pub default_scheme: String, // TODO: use it again
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExecutionResult {
  pub text: String,
  pub status: u16,
  pub headers: SectionRequestHeaders,
  pub timestamp: u128,
  pub duration: u128,
  pub section: Section,
}

impl IntoLua for ExecutionResult {
  fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
    let table = lua.create_table()?;

    table.set("status", self.status)?;
    table.set("text", self.text)?;
    table.set("headers", self.headers)?;
    table.set("timestamp", self.timestamp)?;
    table.set("duration", self.duration)?;
    table.set("section", self.section)?;

    Ok(Value::Table(table))
  }
}

impl FromLua for ExecutionResult {
  fn from_lua(value: Value, _lua: &Lua) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let status = table.get("status")?;
    let text = table.get("text")?;
    let headers = table.get("headers")?;
    let timestamp = table.get("timestamp")?;
    let duration = table.get("duration")?;
    let section = table.get("section")?;

    Ok(Self {
      text,
      status,
      headers,
      timestamp,
      duration,
      section,
    })
  }
}

impl Display for ExecutionResult {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    writeln!(f, "{}", self.status)?;
    for header in self.headers.iter() {
      writeln!(f, "{}: {}", header.name, header.value)?;
    }
    writeln!(f)?;
    writeln!(f, "{}", self.text)
  }
}

impl Runner {
  pub fn new(runtime: Lua, default_scheme: String) -> Self {
    Self {
      runtime,
      default_scheme,
      ctx: Default::default(),
      hooks: Default::default(),
    }
  }

  pub async fn run(&self, content: &str) -> crate::Result<()> {
    let loaded = self.runtime.load(content);
    loaded.exec_async().await?;

    Ok(())
  }
  pub(crate) fn get_execution_ctx(&self) -> Option<RuntimeExecutionCtx> {
    self.ctx.clone()
  }
  pub(crate) fn set_execution_ctx(&mut self, ctx: RuntimeExecutionCtx) {
    self.ctx = Some(ctx);
  }
}
