use std::collections::HashMap;

use mlua::{Error::RuntimeError, FromLua, Function, IntoLua, Value};

pub struct RegisterScriptInput {
  pub name: String,
  pub handler: Function,
}

impl IntoLua for RegisterScriptInput {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    table.set("name", self.name)?;
    table.set("handler", self.handler)?;

    Ok(Value::Table(table))
  }
}

impl FromLua for RegisterScriptInput {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let name = table.get("name")?;
    let handler = table.get("handler")?;

    Ok(Self { name, handler })
  }
}

#[derive(Default)]
pub struct ScriptRegistry(HashMap<String, Function>);

impl ScriptRegistry {
  pub fn add(&mut self, name: String, handler: Function) {
    self.0.insert(name, handler);
  }
  pub fn get(&self, name: &str) -> Option<&Function> {
    self.0.get(name)
  }
  pub fn all(&self) -> &HashMap<String, Function> {
    &self.0
  }
}
