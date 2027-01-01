pub mod error;
pub mod headers;
pub mod http;
pub mod multipart;
pub mod parsing;

use std::{
  cell::RefCell,
  fs::{self, OpenOptions},
  io::{BufRead as _, BufReader},
  rc::Rc,
};

use mlua::{FromLua, IntoLua, Lua, LuaOptions, StdLib, Value};

use crate::{
  Lapse,
  runner::{
    ExecutionResult, Runner,
    ctx::RuntimeCtxPayload,
    error::RunnerError,
    runtime::{hooks::HooksApi, json::LapseJsonApi, lapse::LapseLuaApi},
  },
};

use http::HttpRequest;
use multipart::MultipartRequest;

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
impl Section {
  pub fn is_executable(&self) -> bool {
    matches!(self, Section::Http(_) | Section::Multipart(_))
  }
  pub async fn execute(&self) -> crate::Result<ExecutionResult> {
    match self {
      Section::Http(http_request) => http_request.execute().await,
      Section::Multipart(multipart_request) => multipart_request.execute().await,
      Section::Empty | Section::Doc(_) => Err(RunnerError::UnexecutableSection.into()),
    }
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

  pub async fn load_runner(&self) -> crate::Result<Runner> {
    let runtime = Lua::new_with(StdLib::ALL_SAFE, LuaOptions::default())?;
    let hooks = Rc::new(RefCell::new(Default::default()));

    let globals = runtime.globals();
    globals.set("Hooks", HooksApi::new(hooks.clone()))?;

    let init_module_file_path = self.lua_path().join("init.lua");
    let init_module_content = fs::read_to_string(init_module_file_path).unwrap_or_default();

    let curr_env_name = &self.current_env().unwrap_or_default();
    let mut env = self.get_env(curr_env_name)?;

    globals.set("Env", env.variables)?;
    globals.set("Secret", env.secrets)?;

    let config = std::mem::take(&mut env.config);

    globals.set("Json", LapseJsonApi)?;

    let module = runtime.load(init_module_content);

    module.exec_async().await?;

    globals.remove("Hooks")?;

    let default_scheme = env.config.default_scheme.to_string();

    let runner = Runner {
      runtime,
      hooks,
      default_scheme,
    };

    // Runner basically just holds smart pointers, so it is fine to clone it
    globals.set(
      "Lapse",
      LapseLuaApi::new(self.clone(), config, runner.clone()),
    )?;

    Ok(runner)
  }
  /// Executes a document with the given name
  pub async fn execute_document(
    &self,
    name: &str,
    runner: &Runner,
  ) -> crate::Result<ExecutionResult> {
    let req = self.read_document(name)?;

    let mut runtime = runner.init_runtime(RuntimeCtxPayload::PreEvaluation(req));
    let response = runtime.execute().await?;

    self.save_log(&response)?;

    Ok(response)
  }
}
