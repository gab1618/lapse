use std::fs;

use crate::{Lapse, runner::error::RunnerError};

impl Lapse {
  pub async fn run_script(&self, name: &str) -> crate::Result<()> {
    let script_path = self.scripts_path().join(name).with_extension("lua");

    let script_content = fs::read_to_string(script_path).map_err(RunnerError::ReadScriptFile)?;
    let runner = self.load_runner().await?;

    runner.set_execution_path(&self.scripts_path().display().to_string())?;

    runner.run(&script_content).await?;

    Ok(())
  }
}
