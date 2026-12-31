use crate::{
  runner::{ExecutionResult, Runner, ctx::RuntimeExecutionCtx, error::RunnerError},
  section::{Section, parsing::parse_document},
};

impl Runner {
  /// Executes the hooks corresponding to the given execution stage and also updates the current
  /// execution context with the values already modified by the hooks
  async fn execute_hooks(&mut self, mut ctx: RuntimeExecutionCtx) -> crate::Result<()> {
    let hooks = self.hooks.borrow();
    let found_hooks = hooks.get(&ctx.as_event());
    if let Some(hooks) = found_hooks {
      for hook in hooks {
        ctx = hook.call(ctx)?;
      }
    }
    drop(hooks);

    self.set_execution_ctx(ctx);

    Ok(())
  }
  pub async fn execute(&mut self, req: &str) -> crate::Result<ExecutionResult> {
    self
      .execute_hooks(RuntimeExecutionCtx::PreEvaluation(req.to_string()))
      .await?;

    loop {
      let curr_ctx = self
        .get_execution_ctx()
        .ok_or(RunnerError::ExecutionContextNotFound)?;
      match curr_ctx {
        RuntimeExecutionCtx::PostExecution(execution_result) => return Ok(execution_result),
        _ => self.next(curr_ctx).await?,
      }
    }
  }

  /// Executes current execution context and then forwards to next stage, while also triggering the
  /// corresponding events
  async fn next(&mut self, ctx: RuntimeExecutionCtx) -> crate::Result<()> {
    match ctx {
      RuntimeExecutionCtx::PreEvaluation(content) => {
        let resolved = self.eval(&content)?;
        self
          .execute_hooks(RuntimeExecutionCtx::PreParsing(resolved))
          .await?;
      }
      RuntimeExecutionCtx::PreParsing(content) => {
        let parsed_sections = parse_document(&content)?;

        let executable_section = parsed_sections
          .into_iter()
          .find(|section| section.is_executable())
          .ok_or(RunnerError::NoExecutableSection)?;

        self
          .execute_hooks(RuntimeExecutionCtx::PreExecution(executable_section))
          .await?;
      }
      RuntimeExecutionCtx::PreExecution(section) => {
        let result = self.execute_section(section).await?;
        self
          .execute_hooks(RuntimeExecutionCtx::PostExecution(result))
          .await?;
      }
      RuntimeExecutionCtx::PostExecution(_result) => {}
    }

    Ok(())
  }

  pub async fn execute_section(&self, section: Section) -> crate::Result<ExecutionResult> {
    match section {
      Section::Http(http_request) => http_request.execute().await,
      Section::Multipart(multipart_request) => multipart_request.execute().await,
      Section::Empty | Section::Doc(_) => Err(RunnerError::UnexecutableSection.into()),
    }
  }
}
