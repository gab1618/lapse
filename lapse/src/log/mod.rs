pub mod error;
pub mod iter;

use std::fs::{self, OpenOptions};

use mlua::{IntoLua, Value};

use crate::{Lapse, log::error::LogError, runner::ExecutionResult};

#[cfg(test)]
mod test;

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct ResponseLog {
  pub request: String,
  pub result: ExecutionResult,
}

impl IntoLua for ResponseLog {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    let table = lua.create_table()?;

    table.set("text", self.result.text)?;
    table.set("status", self.result.status)?;
    table.set("headers", self.result.headers)?;
    table.set("timestamp", self.result.timestamp)?;
    table.set("duration", self.result.duration)?;
    table.set("section", self.result.section)?;

    Ok(Value::Table(table))
  }
}

impl Lapse {
  pub fn save_log(&self, log: &ResponseLog) -> crate::Result<()> {
    // Ensure logs path exists
    fs::create_dir_all(self.logs_path()).map_err(LogError::EnsureLogsDir)?;

    let filename = log.result.timestamp.to_string();

    let full_file_path = self.logs_path().join(filename);

    let f = OpenOptions::new()
      .write(true)
      .create(true)
      .truncate(true)
      .open(full_file_path)
      .map_err(LogError::OpenLogFile)?;

    serde_json::to_writer_pretty(f, log).map_err(|_| LogError::SaveLogfile)?;

    Ok(())
  }
}
