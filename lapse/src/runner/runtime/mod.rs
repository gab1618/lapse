use std::{cell::RefCell, rc::Rc};

use crate::{
  runner::{
    ExecutionResult, Runner, ctx::RuntimeExecutionCtx, error::RunnerError, runtime::hooks::Hooks,
  },
  section::parsing::parse_document,
};

pub mod hooks;
pub mod json;
pub mod lapse;

/// Is a state machine that executes from request evaluation to parsing. It acts like a state
/// machine so that it can let Lua hooks interact and modify the main flow on each step
pub struct RuntimeCtx {
  payload: RuntimeExecutionCtx,
  hooks: Rc<RefCell<Hooks>>,
  runner: Runner,
}

impl RuntimeCtx {
  pub fn new(payload: RuntimeExecutionCtx, hooks: Rc<RefCell<Hooks>>, runner: Runner) -> Self {
    Self {
      payload,
      hooks,
      runner,
    }
  }
  async fn execute_hooks(&mut self, mut ctx: RuntimeExecutionCtx) -> crate::Result<()> {
    let hooks = self.hooks.borrow();
    let found_hooks = hooks.get(&ctx.as_event());
    if let Some(hooks) = found_hooks {
      for hook in hooks {
        ctx = hook.call(ctx)?;
      }
    }
    drop(hooks);

    self.payload = ctx;

    Ok(())
  }
  pub async fn execute(&mut self) -> crate::Result<ExecutionResult> {
    self.execute_hooks(self.payload.clone()).await?;

    loop {
      match &self.payload {
        RuntimeExecutionCtx::PostExecution(execution_result) => {
          return Ok(execution_result.clone());
        }
        _ => self.next().await?,
      }
    }
  }

  /// Executes current execution context and then forwards to next stage, while also triggering the
  /// corresponding events
  async fn next(&mut self) -> crate::Result<()> {
    match &self.payload {
      RuntimeExecutionCtx::PreEvaluation(content) => {
        let resolved = self.runner.eval(content)?;
        self
          .execute_hooks(RuntimeExecutionCtx::PreParsing(resolved))
          .await?;
      }
      RuntimeExecutionCtx::PreParsing(content) => {
        let parsed_sections = parse_document(content)?;

        let executable_section = parsed_sections
          .into_iter()
          .find(|section| section.is_executable())
          .ok_or(RunnerError::NoExecutableSection)?;

        self
          .execute_hooks(RuntimeExecutionCtx::PreExecution(executable_section))
          .await?;
      }
      RuntimeExecutionCtx::PreExecution(section) => {
        let result = section.execute().await?;
        self
          .execute_hooks(RuntimeExecutionCtx::PostExecution(result))
          .await?;
      }
      RuntimeExecutionCtx::PostExecution(_result) => {}
    }

    Ok(())
  }
}
