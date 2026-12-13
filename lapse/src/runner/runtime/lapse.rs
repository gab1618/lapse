use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  request::{HttpRequest, parsing::parse_request_http},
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

      Ok(parsed)
    });
    methods.add_async_method_mut("request", |lua, this, req: HttpRequest| async move {
      let runner = Runner::new(
        lua,
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      runner
        .execute_request(req)
        .await
        .map_err(|_| mlua::Error::RuntimeError("Error when executing request".to_string()))
    });
  }
}
