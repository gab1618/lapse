use chumsky::Parser;
use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  request::{HttpRequest, parsing::section::http::http_section_parser},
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

impl UserData for LapseLuaApi {
  fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
    methods.add_method("get_request", |lua, this, name: String| {
      let raw_req = this
        .lapse
        .read_request_file(&name)
        .map_err(|_| mlua::Error::RuntimeError(format!("Could not find request {}", name)))?;

      let runner = Runner::new(
        lua.clone(),
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      let resolved_req = runner
        .eval(&raw_req)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse request: {err}")))?;

      let parsed = http_section_parser()
        .parse(&resolved_req)
        .into_result()
        .map_err(|_| mlua::Error::RuntimeError("Could not parse request".to_string()))?;

      Ok(parsed)
    });
    methods.add_async_method_mut("request", |lua, this, req: HttpRequest| async move {
      let runner = Runner::new(
        lua,
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      runner
        .execute_http_request(req)
        .await
        .map_err(|_| mlua::Error::RuntimeError("Error when executing request".to_string()))
    });
  }
}
