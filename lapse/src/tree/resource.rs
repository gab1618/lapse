pub enum Resource {
  Documents,
  Env,
  Scripts,
}

impl From<Resource> for &'static str {
  fn from(value: Resource) -> Self {
    match value {
      Resource::Documents => "documents",
      Resource::Env => "env",
      Resource::Scripts => "scripts",
    }
  }
}
