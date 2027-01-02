use lapse::tree::{FlatTreeConfig, resource::Resource};

use crate::{collection::output_tree, command::open_lapse};

pub async fn run(script: &str) -> crate::Result<()> {
  let lapse = open_lapse()?;

  lapse.run_script(script).await?;

  Ok(())
}

pub fn ls(path: Option<String>) -> crate::Result<()> {
  let lapse = open_lapse()?;
  let tree = lapse.get_resource_tree(Resource::Scripts, path)?;

  let flatlist_config = FlatTreeConfig::default().include_dirs(true);
  output_tree(&tree, flatlist_config);

  Ok(())
}
