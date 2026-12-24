pub mod eval;
pub mod http;
pub mod runtime;
pub mod value;

#[cfg(test)]
mod test;

use mlua::{IntoLua, Lua, Value};

use std::{collections::HashMap, fmt::Display};

use crate::{env::hook::Event, request::parsing::section::Section};

pub struct Runner {
  runtime: Lua,
  hooks: HashMap<Event, Vec<String>>,
  default_scheme: String, // TODO: use it again
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExecutionResult {
  pub text: String,
  pub status: u16,
  pub headers: HashMap<String, String>,
  pub timestamp: u128,
  pub duration: u128,
  pub resolved_request: Section,
}

impl IntoLua for ExecutionResult {
  fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
    let table = lua.create_table()?;

    table.set("status", self.status)?;
    table.set("text", self.text)?;
    table.set("headers", self.headers)?;
    table.set("timestamp", self.timestamp)?;
    table.set("duration", self.duration)?;
    table.set("resolved_request", self.resolved_request)?;

    Ok(Value::Table(table))
  }
}

impl Display for ExecutionResult {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    writeln!(f, "{}", self.status)?;
    for (header, value) in &self.headers {
      writeln!(f, "{}: {}", header, value)?;
    }
    writeln!(f)?;
    writeln!(f, "{}", self.text)
  }
}

impl Runner {
  pub fn new(runtime: Lua, hooks: HashMap<Event, Vec<String>>, default_scheme: String) -> Self {
    Self {
      runtime,
      hooks,
      default_scheme,
    }
  }
}
