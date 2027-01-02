use colored::Colorize;
use lapse::tree::{FlatTreeConfig, Tree};

use crate::{command::open_lapse, select::select_tree_entry};

pub async fn run(script: Option<String>) -> crate::Result<()> {
  let lapse = open_lapse()?;
  let runner = lapse.load_runner().await?;

  let scripts = runner.scripts.borrow();
  let all_scripts = scripts.all();

  let scripts_names = all_scripts
    .keys()
    .map(String::to_string)
    .collect::<Vec<_>>();

  let scripts_tree: Tree = scripts_names.into();

  let selected = select_tree_entry(&scripts_tree, script, FlatTreeConfig::default())?;

  runner.run_script(&selected).await?;

  Ok(())
}

pub async fn ls() -> crate::Result<()> {
  let lapse = open_lapse()?;
  let runner = lapse.load_runner().await?;

  let scripts = runner.scripts.borrow();
  let all_entries = scripts.all();

  for entry_name in all_entries.keys() {
    println!("{}", entry_name.cyan());
  }

  Ok(())
}
