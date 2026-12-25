pub mod error;
pub mod parsing;

use mlua::{FromLua, IntoLua, Value};

use crate::request::{HttpRequest, MultipartRequest};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum Section {
  Http(HttpRequest),
  Multipart(MultipartRequest),
  Doc(String),
  #[default]
  Empty,
}

impl IntoLua for Section {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    match self {
      Self::Http(http_request) => {
        let table = lua.create_table()?;

        table.set("kind", "http")?;
        table.set("url", http_request.url)?;
        table.set("method", http_request.method)?;
        table.set("body", http_request.body)?;
        table.set("headers", http_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Multipart(multipart_request) => {
        let table = lua.create_table()?;

        table.set("kind", "multipart")?;
        table.set("url", multipart_request.url)?;
        table.set("body", multipart_request.body)?;
        table.set("headers", multipart_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Doc(content) => {
        let table = lua.create_table()?;

        table.set("kind", "doc")?;
        table.set("content", content)?;

        Ok(Value::Table(table))
      }
      Self::Empty => Ok(Value::Nil),
    }
  }
}
impl FromLua for Section {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let value_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected request to be a table".to_string(),
    ))?;
    let section_kind: String = value_table.get("kind")?;

    match section_kind.as_str() {
      "http" => {
        let url = value_table.get("url")?;
        let method = value_table.get("method")?;
        let body = value_table.get("body")?;
        let headers = value_table.get("headers")?;

        Ok(Self::Http(HttpRequest {
          url,
          method,
          headers,
          body,
        }))
      }
      "multipart" => {
        let url = value_table.get("url")?;
        let body = value_table.get("body")?;
        let headers = value_table.get("headers")?;

        Ok(Self::Multipart(MultipartRequest { url, headers, body }))
      }
      "doc" => {
        let content = value_table.get("content")?;

        Ok(Self::Doc(content))
      }
      unknown => Err(mlua::Error::RuntimeError(format!(
        "Unknown section type: {unknown}"
      ))),
    }
  }
}
