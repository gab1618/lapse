use std::{
  collections::HashMap,
  time::{SystemTime, UNIX_EPOCH},
};

use reqwest::Client;

use crate::{
  env::hook::Event,
  request::{HttpRequest, MultipartRequestValue, error::RequestError, parsing::parse_request_http},
  runner::{ExecutionResult, Runner},
};

impl Runner {
  pub async fn execute(&self, req: &str) -> crate::Result<ExecutionResult> {
    if let Some(pre_request_hooks) = self.hooks.get(&Event::PreRequest) {
      for hook in pre_request_hooks {
        let loaded = self.runtime.load(hook);
        loaded.exec_async().await?;
      }
    }
    let resolved = self.eval(req)?;

    let request = parse_request_http(&resolved, &self.default_scheme)?;

    self.execute_request(request).await
  }
  pub async fn execute_request(&self, request: HttpRequest) -> crate::Result<ExecutionResult> {
    let start_time = SystemTime::now();
    let start_timestamp = start_time
      .duration_since(UNIX_EPOCH)
      .expect("Time should go forward")
      .as_nanos();
    let client = Client::builder()
      .cookie_store(true)
      .build()
      .map_err(RequestError::CreateClient)?;

    let response = if !request.form.is_empty() {
      let mut form = reqwest::multipart::Form::new();

      let headers = request.headers()?;

      for (field, value) in request.form.iter() {
        match value {
          MultipartRequestValue::File(f) => {
            form = form
              .file(field.to_string(), f.to_string())
              .await
              .map_err(|_| RequestError::AddFile)?;
          }
          MultipartRequestValue::Text(s) => {
            form = form.text(field.to_string(), s.to_string());
          }
        }
      }

      client
        .post(&request.url)
        .headers(headers)
        .multipart(form)
        .send()
        .await
        .map_err(RequestError::ExecuteRequest)?
    } else {
      // TODO: find a way around this clone
      let parsed_request: reqwest::Request = request.clone().try_into()?;

      client
        .execute(parsed_request)
        .await
        .map_err(RequestError::ExecuteRequest)?
    };

    let log_headers = response
      .headers()
      .iter()
      .map(|(name, value)| {
        let str_value = value
          .to_str()
          .map_err(RequestError::HeaderToStr)?
          .to_string();

        Ok((name.to_string(), str_value))
      })
      .collect::<crate::Result<HashMap<String, String>>>()?;

    let status_code = response.status().as_u16();
    let response_body = response
      .text()
      .await
      .map_err(RequestError::GetResponseBody)?;

    if let Some(post_request_hooks) = self.hooks.get(&Event::PostRequest) {
      for hook in post_request_hooks {
        let loaded = self.runtime.load(hook);
        loaded.exec_async().await?;
      }
    }

    let response = ExecutionResult {
      text: response_body,
      status: status_code,
      headers: log_headers,
      timestamp: start_timestamp,
      resolved_request: request,
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
}
