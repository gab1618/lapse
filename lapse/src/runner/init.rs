use std::{cell::RefCell, fs, rc::Rc};

use mlua::Lua;

use crate::{
  Lapse,
  runner::runtime::{
    hooks::{Hooks, HooksApi},
    json::LapseJsonApi,
    lapse::LapseLuaApi,
  },
};

pub struct InitModuleLoader {
  space: Lapse,
  runtime: Lua,
  hooks: Rc<RefCell<Hooks>>,
}

impl InitModuleLoader {
  pub async fn load_init_module(self) -> crate::Result<()> {
    let globals = self.runtime.globals();
    globals.set("Hooks", HooksApi::new(self.hooks.clone()))?;

    let init_module_file_path = self.space.lua_path().join("init.lua");
    let init_module_content = fs::read_to_string(init_module_file_path).unwrap_or_default();

    let curr_env_name = &self.space.current_env().unwrap_or_default();
    let mut env = self.space.get_env(curr_env_name)?;

    globals.set("Env", env.variables)?;
    globals.set("Secret", env.secrets)?;

    let config = std::mem::take(&mut env.config);

    let lapse_api = LapseLuaApi::new(self.space.clone(), config);
    globals.set("Lapse", lapse_api)?;
    globals.set("Json", LapseJsonApi)?;

    let module = self.runtime.load(init_module_content);

    module.exec_async().await?;

    globals.remove("Hooks")?;

    Ok(())
  }
  pub fn new(space: Lapse, runtime: Lua, hooks: Rc<RefCell<Hooks>>) -> Self {
    Self {
      space,
      runtime,
      hooks,
    }
  }
}
