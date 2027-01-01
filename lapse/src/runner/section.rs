use crate::runner::{Runner, ctx::RuntimeExecutionCtx, runtime::RuntimeCtx};

impl Runner {
  pub fn init_runtime(&self, payload: RuntimeExecutionCtx) -> RuntimeCtx {
    RuntimeCtx::new(payload, self.hooks.clone(), self.clone())
  }
}
