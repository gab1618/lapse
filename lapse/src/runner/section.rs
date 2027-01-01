use crate::runner::{
  Runner,
  ctx::{RuntimeCtx, RuntimeCtxPayload},
};

impl Runner {
  pub fn init_runtime(&self, payload: RuntimeCtxPayload) -> RuntimeCtx {
    RuntimeCtx::new(payload, self.hooks.clone(), self.clone())
  }
}
