use crate::templates::{LapsePreset, TemplateEntry};

impl LapsePreset {
  pub fn httpbin() -> Self {
    use TemplateEntry::File;

    let base = Self::default();

    let superset = Self::new(vec![
      File(
        "documents/get.ls".to_string(),
        include_str!("../../templates/httpbin/documents/get.ls").to_string(),
      ),
      File(
        "documents/post.ls".to_string(),
        include_str!("../../templates/httpbin/documents/post.ls").to_string(),
      ),
      File(
        "documents/patch.ls".to_string(),
        include_str!("../../templates/httpbin/documents/patch.ls").to_string(),
      ),
      File(
        "documents/delete.ls".to_string(),
        include_str!("../../templates/httpbin/documents/delete.ls").to_string(),
      ),
      File(
        "documents/put.ls".to_string(),
        include_str!("../../templates/httpbin/documents/put.ls").to_string(),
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
