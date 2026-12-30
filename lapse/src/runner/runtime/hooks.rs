use std::{
  cell::RefCell,
  collections::HashMap,
  ops::{Deref, DerefMut},
  rc::Rc,
};

use mlua::{Error::RuntimeError, FromLua, Function, IntoLua, Lua, UserData, Value};

use crate::runner::{Runner, ctx::RuntimeExecutionCtx};

/// The events follow this order:
/// evaluation -> parsing -> execution
#[cfg_attr(test, derive(Debug))]
#[derive(Hash, PartialEq, Eq)]
pub enum Event {
  PreEvaluation,
  PreParsing,
  PreExecution,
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
      .ok_or(RuntimeError(format!(
        "Expected value to be string, got {} instead",
        value.type_name()
      )))?
      .to_str()?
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

pub struct AddHookInput {
  event: Event,
  handler: Function,
}

impl FromLua for AddHookInput {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let handler = table.get("handler")?;
    let event = table.get("event")?;

    Ok(Self { event, handler })
  }
}

impl IntoLua for AddHookInput {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    table.set("event", self.event)?;
    table.set("handler", self.handler)?;

    Ok(Value::Table(table))
  }
}

#[derive(Default)]
pub struct Hooks(HashMap<Event, Vec<Function>>);

pub struct HooksApi {
  hooks: Rc<RefCell<Hooks>>,
}

impl Deref for Hooks {
  type Target = HashMap<Event, Vec<Function>>;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}
impl DerefMut for Hooks {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl UserData for HooksApi {
  fn add_methods<M: mlua::prelude::LuaUserDataMethods<Self>>(methods: &mut M) {
    methods.add_method_mut("add", |_lua, this, input: AddHookInput| {
      let mut hooks = this.hooks.borrow_mut();
      hooks.add(input);
      Ok(())
    });
  }
}

impl Hooks {
  pub fn add(&mut self, args: AddHookInput) {
    let mut found_list = self.0.remove(&args.event).unwrap_or_default();
    found_list.push(args.handler);
    self.0.insert(args.event, found_list);
  }
}

impl HooksApi {
  pub fn new(hooks: Rc<RefCell<Hooks>>) -> Self {
    Self { hooks }
  }
}

impl Runner {
  pub fn add_hook<F>(&self, event: Event, handler: F) -> crate::Result<()>
  where
    F: Fn(&Lua, RuntimeExecutionCtx) -> mlua::prelude::LuaResult<RuntimeExecutionCtx> + 'static,
  {
    let mut hooks = self.hooks.borrow_mut();

    let lua_handler = self.runtime.create_function(handler)?;

    let input = AddHookInput {
      event,
      handler: lua_handler,
    };
    hooks.add(input);

    Ok(())
  }
}
