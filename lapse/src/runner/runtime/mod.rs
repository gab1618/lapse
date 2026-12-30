use std::{cell::RefCell, fs, rc::Rc};

use crate::{
  Lapse,
  runner::{
    Runner,
    ctx::RuntimeExecutionCtx,
    runtime::{
      hooks::{Hooks, HooksApi},
      json::LapseJsonApi,
      lapse::LapseLuaApi,
    },
  },
};
use mlua::Lua;

pub mod hooks;
pub mod json;
pub mod lapse;

impl Runner {
  pub async fn load(space: &Lapse, runtime: Lua, hooks: Rc<RefCell<Hooks>>) -> crate::Result<Self> {
    let globals = runtime.globals();
    globals.set("Hooks", HooksApi::new(hooks.clone()))?;

    let init_module_file_path = space.lua_path().join("init.lua");
    let init_module_content = fs::read_to_string(init_module_file_path).unwrap_or_default();

    let curr_env_name = &space.current_env().unwrap_or_default();
    let mut env = space.get_env(curr_env_name)?;

    globals.set("Env", env.variables)?;
    globals.set("Secret", env.secrets)?;

    let config = std::mem::take(&mut env.config);

    globals.set("Lapse", LapseLuaApi::new(space.clone(), config))?;
    globals.set("Json", LapseJsonApi)?;

    let module = runtime.load(init_module_content);

    module.exec_async().await?;

    globals.remove("Hooks")?;

    let default_scheme = env.config.default_scheme.to_string();

    let runner = Self {
      runtime,
      ctx: Default::default(),
      hooks,
      default_scheme,
    };

    Ok(runner)
  }

  pub async fn run(&self, content: &str) -> crate::Result<()> {
    let loaded = self.runtime.load(content);
    loaded.exec_async().await?;

    Ok(())
  }
  pub(crate) fn get_execution_ctx(&self) -> Option<RuntimeExecutionCtx> {
    self.ctx.clone()
  }
  pub(crate) fn set_execution_ctx(&mut self, ctx: RuntimeExecutionCtx) {
    self.ctx = Some(ctx);
  }
}
