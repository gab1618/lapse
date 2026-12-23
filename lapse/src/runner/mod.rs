pub mod eval;
pub mod http;
pub mod runtime;
pub mod value;

#[cfg(test)]
mod test;

use std::{collections::HashMap, fmt::Display};

use mlua::{IntoLua, Lua, Value};

use crate::{
  env::hook::Event,
  request::{HttpRequest, MultipartRequest},
};

pub struct Runner {
  runtime: Lua,
  hooks: HashMap<Event, Vec<String>>,
  default_scheme: String, // TODO: use it again
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum ResolvedRequest {
  Http(HttpRequest),
  Multipart(MultipartRequest),
}

impl IntoLua for ResolvedRequest {
  fn into_lua(self, lua: &Lua) -> mlua::prelude::LuaResult<Value> {
    match self {
      ResolvedRequest::Http(http_request) => {
        let req = lua.create_table()?;

        req.set("@type", "http")?;
        req.set("url", http_request.url)?;
        req.set("method", http_request.method)?;
        req.set("body", http_request.body)?;
        req.set("headers", http_request.headers)?;

        Ok(Value::Table(req))
      }
      ResolvedRequest::Multipart(multipart_request) => {
        let req = lua.create_table()?;

        req.set("@type", "multipart")?;
        req.set("url", multipart_request.url)?;
        req.set("body", multipart_request.body)?;
        req.set("headers", multipart_request.headers)?;

        Ok(Value::Table(req))
      }
    }
  }
}

impl Default for ResolvedRequest {
  fn default() -> Self {
    Self::Http(HttpRequest::default())
  }
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ExecutionResult {
  pub text: String,
  pub status: u16,
  pub headers: HashMap<String, String>,
  pub timestamp: u128,
  pub duration: u128,
  pub resolved_request: ResolvedRequest,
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
