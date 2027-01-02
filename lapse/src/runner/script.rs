use crate::Lapse;

impl Lapse {
  pub async fn run_script(&self, name: &str) -> crate::Result<()> {
    let runner = self.load_runner().await?;

    runner.run_script(name).await?;

    Ok(())
  }
}
