use std::{collections::HashMap, str::FromStr as _};

use http::{HeaderMap, HeaderName, HeaderValue};
use mlua::{Error::RuntimeError, FromLua, IntoLua, Value};

use crate::section::{error::SectionError, headers::SectionRequestHeaders};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct MultipartRequest {
  pub url: String,
  pub headers: SectionRequestHeaders,
  pub body: HashMap<String, MultipartRequestValue>,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub enum MultipartRequestValue {
  File(String),
  Text(String),
}

impl IntoLua for MultipartRequestValue {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;

    let value = match self {
      MultipartRequestValue::File(file) => {
        table.set("type", "file")?;
        file
      }
      MultipartRequestValue::Text(text) => {
        table.set("type", "text")?;
        text
      }
    };

    table.set("value", value)?;

    Ok(mlua::Value::Table(table))
  }
}

impl FromLua for MultipartRequestValue {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let resolved_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected value to be a table".into(),
    ))?;

    let inner_value = resolved_table.get::<String>("value")?;
    let value_type = resolved_table.get::<String>("type")?;

    match value_type.as_str() {
      "file" => Ok(Self::File(inner_value)),
      "text" => Ok(Self::Text(inner_value)),
      other => Err(mlua::Error::RuntimeError(format!(
        "Invalid type for form value: {other}"
      ))),
    }
  }
}

impl IntoLua for MultipartRequest {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;

    table.set("kind", "multipart")?;
    table.set("is_executable", true)?;

    table.set("url", self.url)?;
    table.set("headers", self.headers)?;
    table.set("body", self.body)?;

    Ok(Value::Table(table))
  }
}

impl FromLua for MultipartRequest {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let table = value
      .as_table()
      .ok_or(RuntimeError("Expected value to be table".to_string()))?;

    let url = table.get("url")?;
    let headers = table.get("headers")?;
    let body = table.get("body")?;

    Ok(Self { url, headers, body })
  }
}

impl MultipartRequest {
  pub fn headers(&self) -> crate::Result<HeaderMap> {
    let headers = self
      .headers
      .iter()
      .map(|header| {
        Ok((
          HeaderName::from_str(&header.name).map_err(|_| SectionError::ParseHeader)?,
          HeaderValue::from_str(&header.value).map_err(|_| SectionError::ParseHeader)?,
        ))
      })
      .collect::<crate::Result<HeaderMap>>()?;

    Ok(headers)
  }
}
