pub mod graphql;
pub mod http;
pub mod multipart;
mod utils;

use chumsky::{prelude::*, text::whitespace};

use crate::section::{
  Section,
  error::SectionError,
  parsing::{
    graphql::graphql_section_parser, http::http_section_parser,
    multipart::multipart_section_parser, utils::breakline::breakline_parser,
  },
};

/// The document parsing happens in two layers: first we split the document into the raw sections,
/// and then we parse each section individually
pub fn parse_document(input: &str) -> crate::Result<Vec<Section>> {
  let raw_sections = document_sections_parser()
    .parse(input)
    .into_result()
    .map_err(|mut errs| {
      let last_error = errs.pop().expect("At least one error is expected");
      let reason = last_error.reason().to_string();

      SectionError::ParseDocument(reason)
    })?;

  let parsed = raw_sections
    .iter()
    .map(|raw| parse_section(raw))
    .collect::<crate::Result<Vec<_>>>()?;

  Ok(parsed)
}

pub fn parse_section(input: &str) -> crate::Result<Section> {
  section_parser()
    .parse(input)
    .into_result()
    .map_err(|mut errs| {
      let last_error = errs.pop().expect("At least one error is expected");
      let reason = last_error.reason().to_string();

      SectionError::ParseSection(reason).into()
    })
}

fn section_marker_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  just('@')
    .ignore_then(
      any()
        .filter(|c: &char| c.is_alphanumeric())
        .repeated()
        .at_least(1),
    )
    .then_ignore(breakline_parser())
    .to_slice()
    .map(str::to_string)
}

fn section_body_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  section_marker_parser()
    .not()
    .ignore_then(any())
    .repeated()
    .to_slice()
    .map(str::to_string)
}
fn delimited_section_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  section_marker_parser()
    .then(section_body_parser())
    .to_slice()
    .map(str::to_string)
}

fn document_sections_parser<'a>()
-> impl Parser<'a, &'a str, Vec<String>, extra::Err<Rich<'a, char>>> {
  delimited_section_parser().repeated().collect()
}

fn section_parser<'a>() -> impl Parser<'a, &'a str, Section, extra::Err<Rich<'a, char>>> {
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
    .ignore_then(
      any()
        .repeated()
        .at_least(1)
        .to_slice()
        .map(|content: &str| Section::Doc(content.to_string())),
    )
    .labelled("Doc section");

  let marked_graphql_parser = just("graphql")
    .then_ignore(whitespace())
    .ignore_then(graphql_section_parser())
    .map(Section::GraphQL)
    .labelled("GraphQL section");

  choice((
    marked_http_parser,
    marked_multipart_parser,
    marked_doc_parser,
    marked_graphql_parser,
  ))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_parse_http_section() {
    let input = include_str!("../../../assets/sections/http.ls");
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
    let input = include_str!("../../../assets/sections/http-without-headers.ls");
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
    let input = include_str!("../../../assets/sections/http-without-body.ls");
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
    let input = include_str!("../../../assets/sections/http-inline-only.ls");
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
    let input = include_str!("../../../assets/sections/multipart.ls");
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
    let input = include_str!("../../../assets/sections/multipart-without-headers.ls");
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
    let input = include_str!("../../../assets/sections/multipart-without-body.ls");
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
    let input = include_str!("../../../assets/sections/multipart-inline-only.ls");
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
  fn test_split_parse_document() {
    let input = include_str!("../../../assets/sections/full-doc.ls");
    let result = document_sections_parser()
      .parse(input)
      .into_result()
      .unwrap();

    assert_eq!(result.len(), 2);
  }
  #[test]
  fn test_parse_document() {
    let input = include_str!("../../../assets/sections/full-doc.ls");
    let mut result = parse_document(input).unwrap();
    assert_eq!(result.len(), 2);

    let doc_section = result.pop().unwrap();
    let http_section = result.pop().unwrap();

    match doc_section {
      Section::Doc(content) => assert_eq!(content, "# Main title\n"),
      _ => panic!("Expected doc section"),
    }

    match http_section {
      Section::Http(http_request) => assert_eq!(http_request.method, "GET"),
      _ => panic!("Expected http section"),
    }
  }
}
