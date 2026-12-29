use std::{
  fs,
  sync::{Arc, Mutex},
};

use crate::{
  Lapse,
  runner::{Runner, ctx::RuntimeExecutionCtx, runtime::hooks::HooksApi},
};
use mlua::{Lua, LuaOptions, StdLib};

use json::LapseJsonApi;
use lapse::LapseLuaApi;

pub mod hooks;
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

    let hooks = Arc::new(Mutex::new(Default::default()));

    let mut runner = Self {
      runtime,
      hooks,
      default_scheme,
    };

    runner.execute_initialization_module(&space)?;

    Ok(runner)
  }

  fn execute_initialization_module(&mut self, lapse: &Lapse) -> crate::Result<()> {
    let globals = self.runtime.globals();
    globals
      .set("Hooks", HooksApi::new(self.hooks.clone()))
      .expect("TODO handle this");
    let init_file_path = lapse.lua_path().join("init.lua");
    let init_file_content = fs::read_to_string(init_file_path).expect("TODO handle this error");
    let init_module = self.runtime.load(init_file_content);
    init_module.exec().expect("TODO handle this error");

    // Hooks API is only meant to be available at initialization time
    globals.remove("Hooks").expect("TODO handle this error");

    Ok(())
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
