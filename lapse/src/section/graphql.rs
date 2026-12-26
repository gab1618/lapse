use std::collections::HashMap;

use mlua::{Error::RuntimeError, FromLua, IntoLua};

use crate::{runner::value::Value, section::headers::SectionRequestHeaders};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct GraphQLRequest {
  pub url: String,
  pub query: String,
  pub variables: HashMap<String, Value>,
  pub headers: SectionRequestHeaders,
}

impl IntoLua for GraphQLRequest {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    table.set("kind", "graphql")?;
    table.set("is_executable", true)?;

    table.set("url", self.url)?;
    table.set("headers", self.headers)?;
    table.set("query", self.query)?;
    table.set("variables", self.variables)?;

    Ok(mlua::Value::Table(table))
  }
}

impl FromLua for GraphQLRequest {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let table = value
      .as_table()
      .ok_or(RuntimeError("Expected value to be a table".to_string()))?;

    let url = table.get("url")?;
    let query = table.get("query")?;
    let variables = table.get("variables")?;
    let headers = table.get("headers")?;

    Ok(Self {
      url,
      query,
      variables,
      headers,
    })
  }
}
