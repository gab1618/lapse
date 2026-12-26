use std::str::FromStr as _;

use http::{HeaderMap, HeaderName, HeaderValue, Method};
use mlua::{FromLua, IntoLua, Value};
use reqwest::{Body, Request, Url};

use crate::section::{error::SectionError, headers::SectionRequestHeaders};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct HttpRequest {
  pub url: String,
  pub method: String,
  pub headers: SectionRequestHeaders,
  pub body: String,
}

impl IntoLua for HttpRequest {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;

    table.set("kind", "http")?;
    table.set("is_executable", true)?;

    table.set("url", self.url)?;
    table.set("method", self.method)?;
    table.set("headers", self.headers)?;
    table.set("body", self.body)?;

    Ok(mlua::Value::Table(table))
  }
}

impl FromLua for HttpRequest {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let resolved_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected value to be a table".into(),
    ))?;

    let url = resolved_table.get("url")?;
    let method = resolved_table.get("method")?;
    let headers = resolved_table.get("headers")?;
    let body = resolved_table.get("body")?;

    Ok(Self {
      url,
      method,
      headers,
      body,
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
      .map(|header| {
        Ok((
          HeaderName::from_str(&header.name).map_err(|_| SectionError::ParseHeader)?,
          HeaderValue::from_str(&header.value).map_err(|_| SectionError::ParseHeader)?,
        ))
      })
      .collect::<crate::Result<HeaderMap>>()?;

    Ok(headers)
  }
  pub fn to_reqwest(&self) -> crate::Result<reqwest::Request> {
    let mut req = Request::new(
      Method::from_str(&self.method).map_err(SectionError::ParseMethod)?,
      Url::from_str(&self.url).map_err(|_| SectionError::ParseUrl(self.url.clone()))?,
    );
    let headers = req.headers_mut();

    for header in self.headers.iter() {
      headers.insert(
        HeaderName::from_str(&header.name).map_err(|_| SectionError::ParseHeader)?,
        HeaderValue::from_str(&header.value).map_err(|_| SectionError::ParseHeader)?,
      );
    }

    let body = req.body_mut();
    let parsed_body = Body::from(self.body.clone());

    body.replace(parsed_body);
    Ok(req)
  }
}
