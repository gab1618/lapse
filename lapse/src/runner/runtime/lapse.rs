use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  runner::Runner,
  section::{Section, parsing::parse_document},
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
    methods.add_method("get_document", |_lua, this, name: String| {
      let raw_doc = this
        .lapse
        .read_document(&name)
        .map_err(|_| mlua::Error::RuntimeError(format!("Could not find request {}", name)))?;

      Ok(raw_doc)
    });
    methods.add_method("eval_document", |lua, this, doc: String| {
      let runner = Runner::new(lua.clone(), this.config.default_scheme.to_string());

      let evaluated_doc = runner
        .eval(&doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not evaluate document: {err}")))?;

      Ok(evaluated_doc)
    });
    methods.add_method("parse_document", |_lua, _this, doc: String| {
      let sections = parse_document(&doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse document: {err}")))?;

      Ok(sections)
    });
    methods.add_async_method(
      "execute_section",
      |lua, this, section: Section| async move {
        let runner = Runner::new(lua.clone(), this.config.default_scheme.to_string());

        let result = runner
          .execute_section(section)
          .await
          .map_err(|err| mlua::Error::RuntimeError(format!("Could not execute section: {err}")))?;

        Ok(result)
      },
    );
    methods.add_async_method("execute_document", |_lua, this, name: String| async move {
      let result = this
        .lapse
        .execute_document(&name)
        .await
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not execute document: {err}")))?;

      Ok(result)
    });
  }
}
