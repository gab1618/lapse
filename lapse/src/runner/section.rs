use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::Client;

use crate::{
  runner::{
    ExecutionResult, Runner, ctx::RuntimeExecutionCtx, error::RunnerError, url::ensure_url_scheme,
  },
  section::{
    Section,
    headers::{SectionRequestHeader, SectionRequestHeaders},
    http::HttpRequest,
    multipart::{MultipartRequest, MultipartRequestValue},
    parsing::parse_document,
  },
};

impl Runner {
  /// Executes the hooks corresponding to the given execution stage and also updates the current
  /// execution context with the values already modified by the hooks
  async fn execute_hooks(&mut self, mut ctx: RuntimeExecutionCtx) -> crate::Result<()> {
    let hooks = self.hooks.borrow();
    let found_hooks = hooks.get(&ctx.as_event());
    if let Some(hooks) = found_hooks {
      for hook in hooks {
        ctx = hook.call(ctx).unwrap();
      }
    }
    drop(hooks);

    self.set_execution_ctx(ctx);

    Ok(())
  }
  pub async fn execute(&mut self, req: &str) -> crate::Result<ExecutionResult> {
    self.load_initialization_module().await?;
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
      Section::Http(http_request) => self.execute_http_request(http_request).await,
      Section::Multipart(multipart_request) => {
        self.execute_multipart_request(multipart_request).await
      }
      Section::Empty | Section::Doc(_) => Err(RunnerError::UnexecutableSection.into()),
    }
  }

  pub async fn execute_multipart_request(
    &self,
    request: MultipartRequest,
  ) -> crate::Result<ExecutionResult> {
    let start_time = SystemTime::now();
    let start_timestamp = start_time
      .duration_since(UNIX_EPOCH)
      .expect("Time should go forward")
      .as_nanos();
    let client = Client::builder()
      .cookie_store(true)
      .build()
      .map_err(RunnerError::CreateClient)?;

    let mut form = reqwest::multipart::Form::new();

    for (field, value) in request.body.iter() {
      match value {
        MultipartRequestValue::File(f) => {
          form = form
            .file(field.to_string(), f.to_string())
            .await
            .map_err(|_| RunnerError::AddFile)?;
        }
        MultipartRequestValue::Text(s) => {
          form = form.text(field.to_string(), s.to_string());
        }
      }
    }

    let headers = request.headers()?;

    let ensured_url = ensure_url_scheme(self.default_scheme.clone(), &request.url)?;

    let response = client
      .post(ensured_url)
      .headers(headers)
      .multipart(form)
      .send()
      .await
      .map_err(RunnerError::ExecuteRequest)?;

    let log_headers = response
      .headers()
      .iter()
      .map(|(name, value)| {
        let str_value = value
          .to_str()
          .map_err(RunnerError::HeaderToStr)?
          .to_string();

        Ok(SectionRequestHeader {
          name: name.to_string(),
          value: str_value,
        })
      })
      .collect::<crate::Result<Vec<_>>>()?;

    let status_code = response.status().as_u16();
    let response_body = response
      .text()
      .await
      .map_err(RunnerError::GetResponseBody)?;

    let response = ExecutionResult {
      text: response_body,
      status: status_code,
      headers: SectionRequestHeaders(log_headers),
      timestamp: start_timestamp,
      section: Section::Multipart(request),
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
  pub async fn execute_http_request(
    &self,
    mut request: HttpRequest,
  ) -> crate::Result<ExecutionResult> {
    let start_time = SystemTime::now();
    let start_timestamp = start_time
      .duration_since(UNIX_EPOCH)
      .expect("Time should go forward")
      .as_nanos();
    let client = Client::builder()
      .cookie_store(true)
      .build()
      .map_err(RunnerError::CreateClient)?;

    // Ensure scheme
    let ensured_scheme_url = ensure_url_scheme(self.default_scheme.clone(), &request.url)?;
    request.url = ensured_scheme_url;
    let parsed_request: reqwest::Request = request.to_reqwest()?;

    let response = client
      .execute(parsed_request)
      .await
      .map_err(RunnerError::ExecuteRequest)?;

    let log_headers = response
      .headers()
      .iter()
      .map(|(name, value)| {
        let str_value = value
          .to_str()
          .map_err(RunnerError::HeaderToStr)?
          .to_string();

        Ok(SectionRequestHeader {
          name: name.to_string(),
          value: str_value,
        })
      })
      .collect::<crate::Result<Vec<_>>>()?;

    let status_code = response.status().as_u16();
    let response_body = response
      .text()
      .await
      .map_err(RunnerError::GetResponseBody)?;

    let response = ExecutionResult {
      text: response_body,
      status: status_code,
      headers: SectionRequestHeaders(log_headers),
      timestamp: start_timestamp,
      section: Section::Http(request),
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
}
