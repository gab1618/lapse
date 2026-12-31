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
  runtime: Lua,
  hooks: Rc<RefCell<Hooks>>,
  ctx: Option<RuntimeExecutionCtx>,
  default_scheme: String, // TODO: use it again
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

  pub async fn load(space: &Lapse, runtime: Lua, hooks: Rc<RefCell<Hooks>>) -> crate::Result<Self> {
    let globals = runtime.globals();
    globals.set("Hooks", HooksApi::new(hooks.clone()))?;

    let init_module_file_path = space.lua_path().join("init.lua");
    let init_module_content = fs::read_to_string(init_module_file_path).unwrap_or_default();

    let curr_env_name = &space.current_env().unwrap_or_default();
    let mut env = space.get_env(curr_env_name)?;

    globals.set("Env", env.variables)?;
    globals.set("Secret", env.secrets)?;

    let config = std::mem::take(&mut env.config);

    globals.set("Json", LapseJsonApi)?;

    let module = runtime.load(init_module_content);

    module.exec_async().await?;

    globals.remove("Hooks")?;

    let default_scheme = env.config.default_scheme.to_string();

    let runner = Self {
      runtime,
      ctx: Default::default(),
      hooks,
      default_scheme,
    };

    let shared_runner = Rc::new(RefCell::new(runner.clone()));

    globals.set(
      "Lapse",
      LapseLuaApi::new(space.clone(), config, shared_runner),
    )?;

    Ok(runner)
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
