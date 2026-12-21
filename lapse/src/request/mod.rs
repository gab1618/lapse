use ::http::{HeaderMap, HeaderName, HeaderValue, Method};
use mlua::{FromLua, IntoLua, Value};
use reqwest::{Body, Request, Url};

use crate::{Lapse, request::error::RequestError};
use std::{
  collections::HashMap,
  fs::OpenOptions,
  io::{BufRead, BufReader},
  str::FromStr as _,
};

pub mod error;
pub mod http;
pub mod parsing;

#[cfg(test)]
mod test;

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct HttpRequest {
  pub url: String,
  pub method: String,
  pub headers: HashMap<String, String>,
  pub body: String,
  pub form: HashMap<String, MultipartRequestValue>,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct MultipartRequest {
  pub url: String,
  pub headers: HashMap<String, String>,
  pub body: HashMap<String, MultipartRequestValue>,
}

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct GraphQLRequest {
  pub url: String,
  pub headers: HashMap<String, String>,
  pub query: String, // TODO: add variables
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

impl IntoLua for HttpRequest {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;

    table.set("url", self.url)?;
    table.set("method", self.method)?;
    table.set("headers", self.headers)?;
    table.set("body", self.body)?;
    table.set("form", self.form)?;

    Ok(mlua::Value::Table(table))
  }
}

impl FromLua for HttpRequest {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let resolved_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected value to be a table".into(),
    ))?;

    let url = resolved_table.get::<String>("url")?;
    let method = resolved_table.get::<String>("method")?;
    let headers = resolved_table.get::<HashMap<String, String>>("headers")?;
    let body = resolved_table.get::<String>("body")?;
    let form = resolved_table.get::<HashMap<String, MultipartRequestValue>>("form")?;

    Ok(Self {
      url,
      method,
      headers,
      body,
      form,
    })
  }
}

impl TryFrom<HttpRequest> for reqwest::Request {
  type Error = crate::Error;

  fn try_from(value: HttpRequest) -> Result<Self, Self::Error> {
    value.to_reqwest()
  }
}

impl HttpRequest {
  pub fn headers(&self) -> crate::Result<HeaderMap> {
    let headers = self
      .headers
      .iter()
      .map(|(key, value)| {
        Ok((
          HeaderName::from_str(key).map_err(|_| RequestError::ParseHeader)?,
          HeaderValue::from_str(value).map_err(|_| RequestError::ParseHeader)?,
        ))
      })
      .collect::<crate::Result<HeaderMap>>()?;

    Ok(headers)
  }
  pub fn to_reqwest(&self) -> crate::Result<reqwest::Request> {
    let mut req = Request::new(
      Method::from_str(&self.method).map_err(RequestError::ParseMethod)?,
      Url::from_str(&self.url).map_err(|_| RequestError::ParseUrl)?,
    );
    let headers = req.headers_mut();

    for (name, value) in self.headers.iter() {
      headers.insert(
        HeaderName::from_str(name).map_err(|_| RequestError::ParseHeader)?,
        HeaderValue::from_str(value).map_err(|_| RequestError::ParseHeader)?,
      );
    }

    let body = req.body_mut();
    let parsed_body = Body::from(self.body.clone());

    body.replace(parsed_body);
    Ok(req)
  }
}

pub struct RequestHead {
  pub method: String,
  pub url: String,
}

impl Lapse {
  pub fn get_request_head(&self, name: &str) -> crate::Result<RequestHead> {
    let file_path = self.requests_path().join(name).with_extension("md");
    let f = OpenOptions::new()
      .read(true)
      .open(file_path)
      .map_err(RequestError::ReadRequestFile)?;
    let r = BufReader::new(f);

    let mut lines = r.lines();
    let head_line = lines
      .next()
      .and_then(Result::ok)
      .ok_or(RequestError::EmptyRequestFile)?;

    let mut parts = head_line.split(" ");
    let method = parts.next().ok_or(RequestError::MissingMethod)?;
    let url = parts.next().ok_or(RequestError::MissingUri)?;

    Ok(RequestHead {
      method: method.to_owned(),
      url: url.to_owned(),
    })
  }
  pub fn get_raw_request_http(&self, name: &str) -> crate::Result<String> {
    let file_path = self.requests_path().join(name).with_extension("md");
    let f = OpenOptions::new()
      .read(true)
      .open(file_path)
      .map_err(RequestError::ReadRequestFile)?;

    let r = BufReader::new(f);

    let lines = r.lines();

    let http_lines = lines.take_while(|line| {
      let is_delimiter = line.as_ref().map(|inner| inner == "---").unwrap_or(true);

      !is_delimiter
    });

    let resolved_lines = http_lines
      .map(|line| {
        let resolved = line.map_err(|_| RequestError::ResolveHttpLine)?;

        Ok(resolved)
      })
      .collect::<crate::Result<Vec<_>>>()?;

    let http_content = resolved_lines.join("\n");

    Ok(http_content)
  }
}
