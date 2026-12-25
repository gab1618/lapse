use lapse::{runner::Runner, tree::resource::Resource};

use crate::{
  command::{log::display::DetailedLogEntry, open_lapse},
  select::select_tree_entry,
};

use colored::Colorize;

pub async fn execute(request: Option<String>, body_only: bool, dry_run: bool) -> crate::Result<()> {
  let lapse = open_lapse()?;
  let tree = lapse.get_resource_tree(Resource::Documents, None)?;

  let selected_document = select_tree_entry(&tree, request, Default::default())?;

  let runner = Runner::from_space(&lapse)?;
  let raw_section = lapse.read_document(&selected_document)?;

  if dry_run {
    let resolved = runner.eval(&raw_section)?;
    print!("{resolved}");
    return Ok(());
  }

  println!("{}", selected_document.blue());
  println!("{raw_section}");

  let confirmed = inquire::Confirm::new("Send request?")
    .with_default(true)
    .prompt()
    .unwrap_or(false);

  if !confirmed {
    return Ok(());
  }

  let response = lapse.execute_document(&selected_document).await?;

  if body_only {
    print!("{}", response.result.text);
    return Ok(());
  }

  let formated = DetailedLogEntry(response);

  print!("{}", formated);

  Ok(())
}
