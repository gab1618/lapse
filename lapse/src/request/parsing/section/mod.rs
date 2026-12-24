pub mod error;
pub mod http;
pub mod multipart;
pub mod utils;

use chumsky::{prelude::*, text::whitespace};
use mlua::{FromLua, IntoLua, Value};

use crate::request::{
  HttpRequest, MultipartRequest,
  parsing::section::{
    error::SectionParsingError, http::http_section_parser, multipart::multipart_section_parser,
  },
};

#[cfg_attr(test, derive(Debug, PartialEq))]
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub enum Section {
  Http(HttpRequest),
  Multipart(MultipartRequest),
  Doc(String),
  #[default]
  Empty,
}

impl IntoLua for Section {
  fn into_lua(self, lua: &mlua::prelude::Lua) -> mlua::prelude::LuaResult<mlua::prelude::LuaValue> {
    match self {
      Self::Http(http_request) => {
        let table = lua.create_table()?;

        table.set("kind", "http")?;
        table.set("url", http_request.url)?;
        table.set("method", http_request.method)?;
        table.set("body", http_request.body)?;
        table.set("headers", http_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Multipart(multipart_request) => {
        let table = lua.create_table()?;

        table.set("kind", "multipart")?;
        table.set("url", multipart_request.url)?;
        table.set("body", multipart_request.body)?;
        table.set("headers", multipart_request.headers)?;

        Ok(Value::Table(table))
      }
      Self::Doc(content) => {
        let table = lua.create_table()?;

        table.set("kind", "doc")?;
        table.set("content", content)?;

        Ok(Value::Table(table))
      }
      Self::Empty => Ok(Value::Nil),
    }
  }
}
impl FromLua for Section {
  fn from_lua(
    value: mlua::prelude::LuaValue,
    _lua: &mlua::prelude::Lua,
  ) -> mlua::prelude::LuaResult<Self> {
    let value_table = value.as_table().ok_or(mlua::Error::RuntimeError(
      "Expected request to be a table".to_string(),
    ))?;
    let section_kind: String = value_table.get("kind")?;

    match section_kind.as_str() {
      "http" => {
        let url = value_table.get("url")?;
        let method = value_table.get("method")?;
        let body = value_table.get("body")?;
        let headers = value_table.get("headers")?;

        Ok(Self::Http(HttpRequest {
          url,
          method,
          headers,
          body,
        }))
      }
      "multipart" => {
        let url = value_table.get("url")?;
        let body = value_table.get("body")?;
        let headers = value_table.get("headers")?;

        Ok(Self::Multipart(MultipartRequest { url, headers, body }))
      }
      unknown => Err(mlua::Error::RuntimeError(format!(
        "Unknown section type: {unknown}"
      ))),
    }
  }
}

/// A document is a collection of sections, thus, this parser returns a list of sections
pub fn document_parser<'a>() -> impl Parser<'a, &'a str, Vec<Section>, extra::Err<Rich<'a, char>>> {
  section_parser().repeated().collect::<Vec<_>>()
}

pub fn parse_section(input: &str) -> crate::Result<Section> {
  section_parser()
    .parse(input)
    .into_result()
    .map_err(|mut errs| {
      let last_error = errs.pop().expect("At least one error is expected");
      let reason = last_error.reason().to_string();

      SectionParsingError::ParseSection(reason).into()
    })
}

pub fn section_parser<'a>() -> impl Parser<'a, &'a str, Section, extra::Err<Rich<'a, char>>> {
  let marked_http_parser = just("@http")
    .then_ignore(whitespace())
    .ignore_then(http_section_parser())
    .map(Section::Http)
    .labelled("Http section");

  let marked_multipart_parser = just("@multipart")
    .then_ignore(whitespace())
    .ignore_then(multipart_section_parser())
    .map(Section::Multipart)
    .labelled("Multipart section");

  let marked_doc_parser = just("@doc")
    .then_ignore(whitespace())
    .then(any().repeated().at_least(1))
    .to_slice()
    .map(|content: &str| Section::Doc(content.to_string()))
    .labelled("Doc section");

  choice((
    marked_http_parser,
    marked_multipart_parser,
    marked_doc_parser,
  ))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_parse_http_section() {
    let input = include_str!("../../../../assets/sections/http.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(http_request) => http_request,
      _ => panic!("Expected a http request"),
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 2);
  }

  #[test]
  fn test_parse_http_without_headers() {
    let input = include_str!("../../../../assets/sections/http-without-headers.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(http_request) => http_request,
      _ => panic!("Expected a http request"),
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
  }

  #[test]
  fn test_parse_http_without_body() {
    let input = include_str!("../../../../assets/sections/http-without-body.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(http_request) => http_request,
      _ => panic!("Expected a http request"),
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 2);
    assert_eq!(request.body, "");
  }

  #[test]
  fn test_parse_inline_only_http() {
    let input = include_str!("../../../../assets/sections/http-inline-only.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(http_request) => http_request,
      _ => panic!("Expected a http request"),
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
    assert_eq!(request.body, "");
  }

  #[test]
  fn test_parse_multipart_section() {
    let input = include_str!("../../../../assets/sections/multipart.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Multipart(multipart) => multipart,
      _ => panic!("Expected a multipart request"),
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 1);
  }

  #[test]
  fn test_parse_multipart_without_headers() {
    let input = include_str!("../../../../assets/sections/multipart-without-headers.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Multipart(multipart) => multipart,
      _ => panic!("Expected a multipart request"),
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
  }

  #[test]
  fn test_parse_multipart_without_body() {
    let input = include_str!("../../../../assets/sections/multipart-without-body.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Multipart(multipart) => multipart,
      _ => panic!("Expected a multipart request"),
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 1);
    assert_eq!(request.body.len(), 0);
  }

  #[test]
  fn test_parse_inline_only_multipart() {
    let input = include_str!("../../../../assets/sections/multipart-inline-only.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Multipart(multipart) => multipart,
      _ => panic!("Expected a multipart request"),
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
    assert_eq!(request.body.len(), 0);
  }
  #[test]
  fn test_parse_document() {
    let input = include_str!("../../../../assets/sections/full-doc.ls");
    let result = document_parser().parse(input).into_result().unwrap();
    assert_eq!(result.len(), 2);
  }
}
