use std::{cell::RefCell, rc::Rc};

use crate::{
  Lapse,
  runner::{Runner, ctx::RuntimeExecutionCtx, runtime::hooks::Hooks},
};
use mlua::Lua;

pub mod hooks;
pub mod json;
pub mod lapse;

impl Runner {
  pub fn from_space(space: &Lapse, runtime: Lua, hooks: Rc<RefCell<Hooks>>) -> crate::Result<Self> {
    let curr_env_name = &space.current_env().unwrap_or_default();
    let env = space.get_env(curr_env_name)?;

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
