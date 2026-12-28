use crate::{
  Lapse,
  runner::{Runner, ctx::RuntimeExecutionCtx},
};
use mlua::{Lua, LuaOptions, StdLib};
use std::fs;

use json::LapseJsonApi;
use lapse::LapseLuaApi;

mod json;
mod lapse;

impl Runner {
  pub fn from_space(space: &Lapse) -> crate::Result<Self> {
    let runtime = Lua::new_with(StdLib::ALL_SAFE, LuaOptions::default())?;

    let curr_env_name = &space.current_env().unwrap_or_default();
    let mut env = space.get_env(curr_env_name)?;

    let globals = runtime.globals();
    globals.set("Env", env.variables)?;
    globals.set("Secret", env.secrets)?;

    let default_scheme = env.config.default_scheme.to_string();

    // Config is useless, now that we took the default scheme
    let config = std::mem::take(&mut env.config);

    let lapse_api = LapseLuaApi::new(space.clone(), config);
    globals.set("Lapse", lapse_api)?;
    globals.set("Json", LapseJsonApi)?;

    let hooks = env
      .hooks
      .into_iter()
      .filter_map(|(event, entry)| {
        if !entry.enabled {
          return None;
        }
        let scripts = entry
          .scripts
          .iter()
          .map(|entry| space.scripts_path().join(entry))
          .filter_map(|path| fs::read_to_string(path).ok())
          .collect::<Vec<String>>();

        Some((event, scripts))
      })
      .collect();
    Ok(Self {
      runtime,
      hooks,
      default_scheme,
    })
  }

  pub async fn run(&self, content: &str) -> crate::Result<()> {
    let loaded = self.runtime.load(content);
    loaded.exec_async().await?;

    Ok(())
  }
  pub(crate) fn get_execution_ctx(&self) -> crate::Result<RuntimeExecutionCtx> {
    let ctx = self
      .runtime
      .globals()
      .get("Ctx")
      .expect("TODO handle this err");
    Ok(ctx)
  }
  pub(crate) fn set_execution_ctx(&self, ctx: RuntimeExecutionCtx) -> crate::Result<()> {
    let globals = self.runtime.globals();
    globals.set("Ctx", ctx).expect("TODO handle this");

    Ok(())
  }
}
