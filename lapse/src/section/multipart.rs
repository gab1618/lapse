use std::{
  collections::HashMap,
  str::FromStr as _,
  time::{SystemTime, UNIX_EPOCH},
};

use http::{HeaderMap, HeaderName, HeaderValue};
use mlua::{FromLua, IntoLua, Value};
use reqwest::Client;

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

    let mut form = reqwest::multipart::Form::new();

    for (field, value) in self.body.iter() {
      match value {
        MultipartRequestValue::File(f) => {
          form = form
            .file(field.to_string(), f.to_string())
            .await
            .map_err(|_| RunnerError::AddFile)?;
        }
        MultipartRequestValue::Text(s) => {
          form = form.text(field.to_string(), s.to_string());
        }
      }
    }

    let headers = self.headers()?;

    let response = client
      .post(&self.url)
      .headers(headers)
      .multipart(form)
      .send()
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
      section: Section::Multipart(self.clone()), // TODO: check if this clone is avoidable
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
}
