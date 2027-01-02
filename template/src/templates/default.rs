use crate::templates::{LapsePreset, TemplateEntry};

impl Default for LapsePreset {
  fn default() -> Self {
    use TemplateEntry::{Dir, File};

    Self::new(vec![
      File(
        "documents/get.ls".to_string(),
        include_str!("../../templates/default/documents/get.ls").to_string(),
      ),
      File(
        "env/variables.json".to_string(),
        include_str!("../../templates/default/env/variables.json").to_string(),
      ),
      File(
        "env/secrets.json".to_string(),
        include_str!("../../templates/default/env/secrets.json").to_string(),
      ),
      File(
        "env/config.json".to_string(),
        include_str!("../../templates/default/env/config.json").to_string(),
      ),
      File(
        ".gitignore".to_string(),
        include_str!("../../templates/default/gitignore").to_string(),
      ),
      File(
        "scripts/.luarc.json".to_string(),
        include_str!("../../templates/default/scripts/.luarc.json").to_string(),
      ),
      Dir("scripts/typings".to_string()),
      File(
        "scripts/typings/lapse.lua".to_string(),
        include_str!("../../templates/default/scripts/typings/lapse.lua").to_string(),
      ),
      Dir("lua".to_string()),
      File(
        "lua/init.lua".to_string(),
        include_str!("../../templates/default/lua/init.lua").to_string(),
      ),
      File(
        "lua/.luarc.json".to_string(),
        include_str!("../../templates/default/lua/.luarc.json").to_string(),
      ),
      Dir("lua/typings".to_string()),
      File(
        "lua/typings/hooks.lua".to_string(),
        include_str!("../../templates/default/lua/typings/hooks.lua").to_string(),
      ),
      Dir(".lapse/typings".to_string()),
      File(
        ".lapse/typings/section.lua".to_string(),
        include_str!("../../templates/default/.lapse/typings/section.lua").to_string(),
      ),
      File(
        ".lapse/typings/json.lua".to_string(),
        include_str!("../../templates/default/.lapse/typings/json.lua").to_string(),
      ),
      File(
        ".lapse/typings/globals.lua".to_string(),
        include_str!("../../templates/default/.lapse/typings/globals.lua").to_string(),
      ),
    ])
  }
}

#[cfg(test)]
mod tests {
  use crate::templates::{LapsePreset, test::TestTemplate};

  #[test]
  fn test_load_httpbin_preset() {
    let template = LapsePreset::default();
    let test = TestTemplate::from(template);
    test.load();
  }
}
