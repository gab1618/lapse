use std::{
  collections::HashMap,
  ops::{Deref, DerefMut},
  sync::{Arc, Mutex},
};

use mlua::{FromLua, Function, IntoLua, UserData, Value};

use crate::env::hook::Event;

pub struct AddHookInput {
  event: Event,
  handler: Function,
}

impl FromLua for AddHookInput {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().expect("TODO handle this error");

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
  hooks: Arc<Mutex<Hooks>>,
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
      let mut hooks = this.hooks.lock().expect("TODO handle this error");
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
  pub fn new(hooks: Arc<Mutex<Hooks>>) -> Self {
    Self { hooks }
  }
}
