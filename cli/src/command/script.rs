use colored::Colorize;

use crate::command::open_lapse;

pub async fn run(script: &str) -> crate::Result<()> {
  let lapse = open_lapse()?;

  lapse.run_script(script).await?;

  Ok(())
}

pub async fn ls() -> crate::Result<()> {
  let lapse = open_lapse()?;
  let runner = lapse.load_runner().await?;

  let scripts = runner.scripts.borrow();
  let all_entries = scripts.all();

  for (entry_name, _) in all_entries {
    println!("{}", entry_name.cyan());
  }

  Ok(())
}
