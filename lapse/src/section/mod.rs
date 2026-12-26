pub mod error;
pub mod graphql;
pub mod headers;
pub mod http;
pub mod multipart;
pub mod parsing;

use std::{
  fs::OpenOptions,
  io::{BufRead as _, BufReader},
};

use mlua::{FromLua, IntoLua, Value};

use crate::{
  Lapse,
  log::ResponseLog,
  runner::{ExecutionResult, Runner, error::RunnerError},
  section::graphql::GraphQLRequest,
};

use http::HttpRequest;
use multipart::MultipartRequest;

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum Section {
  Http(HttpRequest),
  Multipart(MultipartRequest),
  GraphQL(GraphQLRequest),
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
        table.set("is_executable", true)?;
        table.set("url", http_request.url)?;
        table.set("method", http_request.method)?;
        table.set("body", http_request.body)?;
        table.set("headers", http_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Multipart(multipart_request) => {
        let table = lua.create_table()?;

        table.set("kind", "multipart")?;
        table.set("is_executable", true)?;
        table.set("url", multipart_request.url)?;
        table.set("body", multipart_request.body)?;
        table.set("headers", multipart_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Doc(content) => {
        let table = lua.create_table()?;

        table.set("kind", "doc")?;
        table.set("content", content)?;
        table.set("is_executable", false)?;

        Ok(Value::Table(table))
      }
      Self::GraphQL(graphql_request) => {
        let table = lua.create_table()?;

        table.set("kind", "graphql")?;
        table.set("is_executable", true)?;
        table.set("url", graphql_request.url)?;
        table.set("query", graphql_request.query)?;
        table.set("variables", graphql_request.variables)?;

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
      "graphql" => {
        let url = value_table.get("url")?;
        let query = value_table.get("query")?;
        let headers = value_table.get("headers")?;
        let variables = value_table.get("variables")?;

        Ok(Self::GraphQL(GraphQLRequest {
          url,
          query,
          variables,
          headers,
        }))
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

impl Section {
  pub fn is_executable(&self) -> bool {
    matches!(self, Section::Http(_) | Section::Multipart(_))
  }
}

impl Lapse {
  pub fn read_document(&self, name: &str) -> crate::Result<String> {
    let file_path = self.documents_path().join(name).with_extension("ls");
    let f = OpenOptions::new()
      .read(true)
      .open(file_path)
      .map_err(RunnerError::ReadRequestFile)?;

    let r = BufReader::new(f);

    let lines = r.lines();

    let resolved_lines = lines
      .map(|line| {
        let resolved = line.map_err(|_| RunnerError::ResolveHttpLine)?;

        Ok(resolved)
      })
      .collect::<crate::Result<Vec<_>>>()?;

    let full_content = resolved_lines.join("\n");

    Ok(full_content)
  }

  fn save_runner_log(&self, log: ExecutionResult, name: String) -> crate::Result<ResponseLog> {
    let log = ResponseLog {
      request: name,
      result: log,
    };

    self.save_log(&log)?;

    Ok(log)
  }
  pub async fn execute_document(&self, name: &str) -> crate::Result<ResponseLog> {
    let req = self.read_document(name)?;
    let runner = Runner::from_space(self)?;

    let response = runner.execute(&req).await?;

    let log = self.save_runner_log(response, name.to_string())?;

    Ok(log)
  }
}
