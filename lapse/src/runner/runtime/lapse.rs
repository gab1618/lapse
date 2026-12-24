use std::sync::Arc;

use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  request::parsing::section::{Section, parse_section},
  runner::Runner,
};

pub struct LapseLuaApi {
  lapse: Arc<Lapse>,
  config: EnvConfig,
}

impl LapseLuaApi {
  pub fn new(lapse: Lapse, config: EnvConfig) -> Self {
    Self {
      lapse: Arc::new(lapse),
      config,
    }
  }
}

impl UserData for LapseLuaApi {
  fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
    methods.add_method("get_section", |lua, this, name: String| {
      let raw_doc = this
        .lapse
        .read_request_file(&name)
        .map_err(|_| mlua::Error::RuntimeError(format!("Could not find request {}", name)))?;

      let runner = Runner::new(
        lua.clone(),
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      let evaluated_doc = runner
        .eval(&raw_doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse request: {err}")))?;

      let parsed = parse_section(&evaluated_doc)
        .map_err(|_| mlua::Error::RuntimeError("Could not parse request".to_string()))?;

      Ok(parsed)
    });
    methods.add_async_method("execute", |lua, this, section: Section| async move {
      let runner = Runner::new(
        lua.clone(),
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      let result = runner
        .execute_section(section)
        .await
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not execute section: {err}")))?;

      Ok(result)
    });
  }
}
