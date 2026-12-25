use std::sync::Arc;

use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  runner::Runner,
  section::{Section, parsing::parse_document},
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
    methods.add_method("get_document", |lua, this, name: String| {
      let raw_doc = this
        .lapse
        .read_document(&name)
        .map_err(|_| mlua::Error::RuntimeError(format!("Could not find request {}", name)))?;

      let runner = Runner::new(
        lua.clone(),
        Default::default(),
        this.config.default_scheme.to_string(),
      );

      let evaluated_doc = runner
        .eval(&raw_doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not evaluate document: {err}")))?;

      let sections = parse_document(&evaluated_doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse document: {err}")))?;

      Ok(sections)
    });
    methods.add_method("is_executable", |_lua, _this, section: Section| {
      Ok(section.is_executable())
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
