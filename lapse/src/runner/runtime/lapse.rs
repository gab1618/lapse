use std::collections::HashMap;

use mlua::{FromLua, IntoLua, UserData, UserDataMethods, Value};

use crate::{
  Lapse,
  env::config::EnvConfig,
  request::{HttpRequest, MultipartRequestValue, parsing::parse_request_http},
  runner::Runner,
};

pub struct LapseLuaApi {
  lapse: Lapse,
  config: EnvConfig,
}

impl LapseLuaApi {
  pub fn new(lapse: Lapse, config: EnvConfig) -> Self {
    Self { lapse, config }
  }
}

struct LuaRequest(HttpRequest);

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

impl IntoLua for LuaRequest {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Value> {
    let table = lua.create_table()?;
    let inner = self.0;

    table.set("url", inner.url)?;
    table.set("method", inner.method)?;
    table.set("headers", inner.headers)?;
    table.set("body", inner.body)?;
    table.set("form", inner.form)?;

    Ok(mlua::Value::Table(table))
  }
}

impl FromLua for LuaRequest {
  fn from_lua(value: Value, _lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<Self> {
    let resolved_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected value to be a table".into(),
    ))?;

    let url = resolved_table.get::<String>("url")?;
    let method = resolved_table.get::<String>("method")?;
    let headers = resolved_table.get::<HashMap<String, String>>("headers")?;
    let body = resolved_table.get::<String>("body")?;
    let form = resolved_table.get::<HashMap<String, MultipartRequestValue>>("form")?;

    Ok(Self(HttpRequest {
      url,
      method,
      headers,
      body,
      form,
    }))
  }
}

impl UserData for LapseLuaApi {
  fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
    methods.add_method("get_request", |lua, this, name: String| {
      let raw_req = this
        .lapse
        .get_raw_request_http(&name)
        .map_err(|_| mlua::Error::RuntimeError(format!("Could not find request {}", name)))?;

      let runner = Runner::new(
        lua.clone(), // TODO: find a way around this clone if possible
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      let resolved_req = runner
        .eval(&raw_req)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse request: {err}")))?;

      let parsed = parse_request_http(&resolved_req, &this.config.default_scheme.to_string())
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse request: {err}")))?;

      let as_lua = LuaRequest(parsed);
      Ok(as_lua)
    });
    methods.add_async_method_mut("request", |lua, this, req: LuaRequest| async move {
      let runner = Runner::new(
        lua,
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      runner
        .execute_request(req.0)
        .await
        .map_err(|_| mlua::Error::RuntimeError("Error when executing request".to_string()))
    });
  }
}
