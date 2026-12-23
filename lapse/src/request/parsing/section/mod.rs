pub mod error;
pub mod http;
pub mod multipart;
pub mod utils;

use chumsky::{prelude::*, text::whitespace};

use crate::request::{
  HttpRequest, MultipartRequest,
  parsing::section::{
    error::SectionParsingError, http::http_section_parser, multipart::multipart_section_parser,
  },
};

pub enum Section {
  Http(HttpRequest),
  Multipart(MultipartRequest),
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

  choice((marked_http_parser, marked_multipart_parser))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_parse_http_section() {
    let input = include_str!("../../../../assets/sections/http.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Multipart(_) => panic!("Expected a http request"),
      Section::Http(http_request) => http_request,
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
      Section::Multipart(_) => panic!("Expected a http request"),
      Section::Http(http_request) => http_request,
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
      Section::Multipart(_) => panic!("Expected a http request"),
      Section::Http(http_request) => http_request,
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
      Section::Multipart(_) => panic!("Expected a http request"),
      Section::Http(http_request) => http_request,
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
      Section::Http(_) => panic!("Expected a multipart request"),
      Section::Multipart(multipart) => multipart,
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 1);
  }

  #[test]
  fn test_parse_multipart_without_headers() {
    let input = include_str!("../../../../assets/sections/multipart-without-headers.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(_) => panic!("Expected a multipart request"),
      Section::Multipart(multipart) => multipart,
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
  }

  #[test]
  fn test_parse_multipart_without_body() {
    let input = include_str!("../../../../assets/sections/multipart-without-body.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(_) => panic!("Expected a multipart request"),
      Section::Multipart(multipart) => multipart,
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
      Section::Http(_) => panic!("Expected a multipart request"),
      Section::Multipart(multipart) => multipart,
    };

    assert_eq!(request.url, "https://google.com");
    assert_eq!(request.headers.len(), 0);
    assert_eq!(request.body.len(), 0);
  }
}
