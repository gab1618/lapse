use std::{
  collections::HashMap,
  time::{SystemTime, UNIX_EPOCH},
};

use chumsky::Parser;
use reqwest::Client;

use crate::{
  env::hook::Event,
  request::{
    HttpRequest, MultipartRequest, MultipartRequestValue,
    error::RequestError,
    parsing::section::{Section, section_parser},
  },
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

    // TODO: add proper error handling
    let parsed_section = section_parser().parse(&resolved).unwrap();

    match parsed_section {
      Section::Http(http_request) => self.execute_http_request(http_request).await,
      Section::Multipart(multipart_request) => {
        self.execute_multipart_request(multipart_request).await
      }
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
      .map_err(RequestError::CreateClient)?;

    let mut form = reqwest::multipart::Form::new();

    for (field, value) in request.body.iter() {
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

    let headers = request.headers()?;

    let response = client
      .post(&request.url)
      .headers(headers)
      .multipart(form)
      .send()
      .await
      .map_err(RequestError::ExecuteRequest)?;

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
    // TODO: send the actual multipart request with all details
    let response = ExecutionResult {
      text: response_body,
      status: status_code,
      headers: log_headers,
      timestamp: start_timestamp,
      resolved_request: HttpRequest {
        url: Default::default(),
        method: "GET".to_string(),
        headers: Default::default(),
        body: Default::default(),
      },
      duration: start_time
        .elapsed()
        .expect("Time should go forward")
        .as_nanos(),
    };

    Ok(response)
  }
  pub async fn execute_http_request(&self, request: HttpRequest) -> crate::Result<ExecutionResult> {
    let start_time = SystemTime::now();
    let start_timestamp = start_time
      .duration_since(UNIX_EPOCH)
      .expect("Time should go forward")
      .as_nanos();
    let client = Client::builder()
      .cookie_store(true)
      .build()
      .map_err(RequestError::CreateClient)?;

    let parsed_request: reqwest::Request = request.to_reqwest()?;

    let response = client
      .execute(parsed_request)
      .await
      .map_err(RequestError::ExecuteRequest)?;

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
