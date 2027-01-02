use std::ops::{Deref, DerefMut};

use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct SectionRequestHeader {
  pub name: String,
  pub value: String,
}

impl IntoLua for SectionRequestHeader {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;

    table.set("name", self.name)?;
    table.set("value", self.value)?;

    Ok(Value::Table(table))
  }
}

impl FromLua for SectionRequestHeader {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let name = table.get("name")?;
    let value = table.get("value")?;

    Ok(Self { name, value })
  }
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct SectionRequestHeaders(pub Vec<SectionRequestHeader>);

impl Deref for SectionRequestHeaders {
  type Target = Vec<SectionRequestHeader>;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl DerefMut for SectionRequestHeaders {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

impl FromLua for SectionRequestHeaders {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let as_table = value.as_table().ok_or(RuntimeError(format!(
      "Expected value to be table, got {} instead",
      value.type_name()
    )))?;

    let mut result = SectionRequestHeaders::default();

    for entry in as_table.pairs::<i32, SectionRequestHeader>() {
      let (_index, header) = entry?;
      result.push(header);
    }

    Ok(result)
  }
}

impl IntoLua for SectionRequestHeaders {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    for header in self.0.into_iter() {
      table.push(header)?;
    }

    Ok(Value::Table(table))
  }
}

impl SectionRequestHeaders {
  pub fn get(&self, key: &str) -> Vec<&String> {
    self
      .iter()
      .filter(|header| header.name == key)
      .map(|header| &header.value)
      .collect()
  }
}
