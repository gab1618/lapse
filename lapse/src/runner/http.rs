use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::Client;
use serde_json::json;

use crate::{
  env::hook::Event,
  runner::{ExecutionResult, Runner, error::RunnerError, url::ensure_url_scheme},
  section::{
    Section,
    graphql::GraphQLRequest,
    headers::{SectionRequestHeader, SectionRequestHeaders},
    http::HttpRequest,
    multipart::{MultipartRequest, MultipartRequestValue},
    parsing::parse_document,
  },
};

impl Runner {
  async fn execute_hooks(&self, event: Event) -> crate::Result<()> {
    if let Some(hooks) = self.hooks.get(&event) {
      for hook in hooks {
        let loaded = self.runtime.load(hook);
        loaded.exec_async().await?;
      }
    }

    Ok(())
  }
  pub async fn execute(&self, req: &str) -> crate::Result<ExecutionResult> {
    self.execute_hooks(Event::PreEvaluation).await?;
    let resolved = self.eval(req)?;

    self.execute_hooks(Event::PostEvaluation).await?;

    let parsed_sections = parse_document(&resolved)?;

    self.execute_hooks(Event::PostParsing).await?;

    let executable_section = parsed_sections
      .into_iter()
      .find(|section| section.is_executable())
      .ok_or(RunnerError::NoExecutableSection)?;

    self.execute_hooks(Event::PreExecution).await?;
    let result = self.execute_section(executable_section).await?;
    self.execute_hooks(Event::PostExecution).await?;

    Ok(result)
  }

  pub async fn execute_section(&self, section: Section) -> crate::Result<ExecutionResult> {
    match section {
      Section::Http(http_request) => self.execute_http_request(http_request).await,
      Section::Multipart(multipart_request) => {
        self.execute_multipart_request(multipart_request).await
      }
      Section::GraphQL(graphql_request) => self.execute_graphql_request(graphql_request).await,
      _ => Err(RunnerError::UnexecutableSection.into()),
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

    let ensured_url = ensure_url_scheme(&self.default_scheme, &request.url)?;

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
    let ensured_scheme_url = ensure_url_scheme(&self.default_scheme, &request.url)?;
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
  pub async fn execute_graphql_request(
    &self,
    request: GraphQLRequest,
  ) -> crate::Result<ExecutionResult> {
    let as_http = HttpRequest {
      url: request.url,
      method: "POST".to_string(),
      headers: request.headers,
      body: json!({
        "query": request.query,
        "variables": request.variables
      })
      .to_string(),
    };

    self.execute_http_request(as_http).await
  }
}
