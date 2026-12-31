use std::{
  str::FromStr as _,
  time::{SystemTime, UNIX_EPOCH},
};

use http::{HeaderMap, HeaderName, HeaderValue, Method};
use mlua::{FromLua, IntoLua, Value};
use reqwest::{Body, Client, Request, Url};

use crate::{
  runner::{ExecutionResult, error::RunnerError},
  section::{
    Section,
    error::SectionError,
    headers::{SectionRequestHeader, SectionRequestHeaders},
  },
};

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

  pub async fn execute(&self) -> crate::Result<ExecutionResult> {
    let start_time = SystemTime::now();
    let start_timestamp = start_time
      .duration_since(UNIX_EPOCH)
      .expect("Time should go forward")
      .as_nanos();
    let client = Client::builder()
      .cookie_store(true)
      .build()
      .map_err(RunnerError::CreateClient)?;

    // Ensure scheme
    let parsed_request: reqwest::Request = self.to_reqwest()?;

    let response = client
      .execute(parsed_request)
      .await
      .map_err(RunnerError::ExecuteRequest)?;

    let log_headers = response
      .headers()
      .iter()
      .map(|(name, value)| {
        let str_value = value
          .to_str()
          .map_err(RunnerError::HeaderToStr)?
          .to_string();

        Ok(SectionRequestHeader {
          name: name.to_string(),
          value: str_value,
        })
      })
      .collect::<crate::Result<Vec<_>>>()?;

    let status_code = response.status().as_u16();
    let response_body = response
      .text()
      .await
      .map_err(RunnerError::GetResponseBody)?;

    let response = ExecutionResult {
      text: response_body,
      status: status_code,
      headers: SectionRequestHeaders(log_headers),
      timestamp: start_timestamp,
      section: Section::Http(self.clone()), // TODO: check how to avoid this clone
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
}
