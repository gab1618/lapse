pub mod ctx;
pub mod error;
pub mod eval;
pub mod runtime;
pub mod script;
pub mod section;
pub mod value;

#[cfg(test)]
mod test;

use mlua::{Error::RuntimeError, FromLua, IntoLua, Lua, Table, Value};

use std::{cell::RefCell, fmt::Display, rc::Rc};

use crate::{
  runner::{
    ctx::RuntimeCtxPayload,
    error::RunnerError,
    runtime::{hooks::Hooks, scripts::ScriptRegistry},
  },
  section::{Section, headers::SectionRequestHeaders},
};

/// Acts like a wrapper. Its main goal is to implement domain-specific logic around Lua runtime
#[derive(Clone)]
pub struct Runner {
  pub runtime: Lua,
  pub hooks: Rc<RefCell<Hooks>>,
  pub scripts: Rc<RefCell<ScriptRegistry>>,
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
  async fn execute_hooks(&self, ctx: RuntimeCtxPayload) -> crate::Result<RuntimeCtxPayload> {
    let hooks = self.hooks.borrow();
    let found_hooks = hooks.get(&ctx.as_event());
    let lua_val = ctx.into_lua(&self.runtime)?;

    if let Some(hooks) = found_hooks {
      for hook in hooks {
        hook.call::<()>(&lua_val)?;
      }
    }

    let converted_back_val = RuntimeCtxPayload::from_lua(lua_val, &self.runtime)?;

    Ok(converted_back_val)
  }
  pub fn new(runtime: Lua) -> Self {
    Self {
      runtime,
      hooks: Default::default(),
      scripts: Default::default(),
    }
  }

  pub async fn run(&self, content: &str) -> crate::Result<()> {
    let loaded = self.runtime.load(content);
    loaded.exec_async().await?;

    Ok(())
  }

  pub fn set_execution_path(&self, path: &str) -> crate::Result<()> {
    Self::set_runtime_execution_path(&self.runtime, path)
  }

  pub fn set_runtime_execution_path(runtime: &Lua, path: &str) -> crate::Result<()> {
    let globals = runtime.globals();
    let package: Table = globals.get("package")?;

    let formated_full_path = format!("{path}/?/init.lua;{path}/?.lua");

    package.set("path", formated_full_path)?;

    Ok(())
  }

  pub async fn run_script(&self, name: &str) -> crate::Result<()> {
    // Scoped borrow, so that we free the reference before the await
    let script = {
      let scripts = self.scripts.borrow();

      scripts
        .get(name)
        .ok_or(RunnerError::NoScript(name.to_string()))?
        .clone()
    };

    script.call_async::<()>(()).await?;

    Ok(())
  }
}
