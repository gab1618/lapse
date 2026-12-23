use crate::templates::{LapsePreset, TemplateEntry};

impl LapsePreset {
  pub fn httpbin() -> Self {
    use TemplateEntry::File;

    let base = Self::default();

    let superset = Self::new(vec![
      File(
        "requests/get.ls".to_string(),
        include_str!("../../templates/httpbin/requests/get.ls").to_string(),
      ),
      File(
        "requests/post.ls".to_string(),
        include_str!("../../templates/httpbin/requests/post.ls").to_string(),
      ),
      File(
        "requests/patch.ls".to_string(),
        include_str!("../../templates/httpbin/requests/patch.ls").to_string(),
      ),
      File(
        "requests/delete.ls".to_string(),
        include_str!("../../templates/httpbin/requests/delete.ls").to_string(),
      ),
      File(
        "requests/put.ls".to_string(),
        include_str!("../../templates/httpbin/requests/put.ls").to_string(),
      ),
    ]);

    base + superset
  }
}

#[cfg(test)]
mod tests {
  use crate::templates::{LapsePreset, test::TestTemplate};

  #[test]
  fn test_load_httpbin_preset() {
    let template = LapsePreset::httpbin();
    let test = TestTemplate::from(template);
    test.load();
  }
}
