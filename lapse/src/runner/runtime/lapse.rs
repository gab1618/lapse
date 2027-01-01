use mlua::{UserData, UserDataMethods};

use crate::{
  Lapse,
  env::config::EnvConfig,
  runner::{ExecutionResult, Runner, ctx::RuntimeCtxPayload},
  section::{Section, parsing::parse_document},
};

pub struct LapseLuaApi {
  lapse: Lapse,
  config: EnvConfig,
  runner: Runner,
}

impl LapseLuaApi {
  pub fn new(lapse: Lapse, config: EnvConfig, runner: Runner) -> Self {
    Self {
      lapse,
      config,
      runner,
    }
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
    methods.add_async_method("eval_document", |_lua, this, doc: String| async move {
      let event_payload = RuntimeCtxPayload::PreEvaluation(doc);
      let new_payload = this
        .runner
        .execute_hooks(event_payload)
        .await
        .expect("TODO handle this error");

      let as_string: String = new_payload.try_into().expect("TODO handle this error");

      let evaluated_doc = this
        .runner
        .eval(&as_string)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not evaluate document: {err}")))?;

      Ok(evaluated_doc)
    });
    methods.add_async_method("parse_document", |_lua, this, doc: String| async move {
      let event_payload = RuntimeCtxPayload::PreParsing(doc);
      let new_payload = this
        .runner
        .execute_hooks(event_payload)
        .await
        .expect("TODO handle this error");

      let as_pre_parse_doc: String = new_payload.try_into().expect("TODO handle this error");

      let sections = parse_document(&as_pre_parse_doc)
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not parse document: {err}")))?;

      Ok(sections)
    });
    methods.add_async_method(
      "execute_section",
      |_lua, this, section: Section| async move {
        let event_payload = RuntimeCtxPayload::PreExecution(section);
        let new_payload = this
          .runner
          .execute_hooks(event_payload)
          .await
          .expect("TODO add error handling here");
        let as_section: Section = new_payload.try_into().expect("TODO handle this error");

        let result = as_section
          .execute()
          .await
          .map_err(|err| mlua::Error::RuntimeError(format!("Could not execute section: {err}")))?;

        let result_payload = RuntimeCtxPayload::PostExecution(result);
        let new_payload = this
          .runner
          .execute_hooks(result_payload)
          .await
          .expect("TODO handle this error");
        let as_result: ExecutionResult = new_payload.try_into().expect("TODO handle this error");

        Ok(as_result)
      },
    );
    methods.add_async_method("execute_document", |_lua, this, name: String| async move {
      let result = this
        .lapse
        .execute_document(&name, &this.runner)
        .await
        .map_err(|err| mlua::Error::RuntimeError(format!("Could not execute document: {err}")))?;

      Ok(result)
    });
  }
}
