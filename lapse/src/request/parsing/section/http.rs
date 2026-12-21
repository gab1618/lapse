use std::collections::HashMap;

use chumsky::{prelude::*, text::inline_whitespace};

use crate::request::HttpRequest;

pub fn http_section_parser<'a>() -> impl Parser<'a, &'a str, HttpRequest, extra::Err<Rich<'a, char>>>
{
  inline_http_parser()
    .then_ignore(breakline_parser().or_not())
    .then(headers_http_parser().or_not())
    .map(|(inline, headers)| HttpRequest {
      url: inline.url,
      method: inline.method,
      headers: headers.unwrap_or_default(),
      body: Default::default(),
      form: Default::default(),
    })
    .then_ignore(breakline_parser().or_not())
    .then(any().repeated().to_slice().map(str::to_string))
    .map(|(mut req, body)| {
      req.body = body;
      req
    })
}

struct InlineHttpPortion {
  method: String,
  url: String,
}

fn string_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  any()
    .filter(|c: &char| !c.is_whitespace())
    .repeated()
    .at_least(1)
    .to_slice()
    .map(str::to_string)
}

fn breakline_parser<'a>() -> impl Parser<'a, &'a str, (), extra::Err<Rich<'a, char>>> {
  choice((just("\r\n"), just("\n"))).ignored()
}

fn inline_http_parser<'a>()
-> impl Parser<'a, &'a str, InlineHttpPortion, extra::Err<Rich<'a, char>>> {
  string_parser()
    .then_ignore(inline_whitespace())
    .then(string_parser())
    .map(|(method, url)| InlineHttpPortion { method, url })
    .labelled("Inline http")
}
fn headers_http_parser<'a>()
-> impl Parser<'a, &'a str, HashMap<String, String>, extra::Err<Rich<'a, char>>> {
  header_line_parser()
    .separated_by(breakline_parser())
    .at_least(1)
    .collect::<HashMap<_, _>>()
    .labelled("Headers parser")
}

fn header_line_parser<'a>() -> impl Parser<'a, &'a str, (String, String), extra::Err<Rich<'a, char>>>
{
  let header_name = none_of(":")
    .filter(|c: &char| !c.is_whitespace())
    .repeated()
    .at_least(1)
    .to_slice()
    .map(str::to_string)
    .labelled("Header name");

  let header_value = none_of("\r\n")
    .repeated()
    .at_least(1)
    .to_slice()
    .map(|s: &str| s.trim().to_string())
    .labelled("Header value");

  header_name
    .then_ignore(inline_whitespace())
    .then_ignore(just(":"))
    .then_ignore(inline_whitespace())
    .then(header_value)
    .labelled("Header line")
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_parse_inline() {
    let result = inline_http_parser()
      .parse("GET https://google.com")
      .unwrap();

    assert_eq!(result.method, "GET");
    assert_eq!(result.url, "https://google.com");
  }

  #[test]
  fn test_header_line_parse() {
    let input = "content-type: application/json";
    let (key, value) = header_line_parser().parse(input).unwrap();
    assert_eq!(key, "content-type");
    assert_eq!(value, "application/json");
  }

  #[test]
  fn test_parse_headers() {
    let input = "header1: value1\nheader2: value2\nheader3: value3";

    let result = headers_http_parser().parse(input).into_result().unwrap();
    assert_eq!(result.len(), 3);
    assert_eq!(result.get("header1").unwrap(), "value1");
    assert_eq!(result.get("header2").unwrap(), "value2");
    assert_eq!(result.get("header3").unwrap(), "value3");
  }

  #[test]
  fn test_parse_http_request() {
    let input = "GET https://google.com\nheader1: value1\nheader2: value2\nheader3: value3\n{}";

    let result = http_section_parser().parse(input).into_result().unwrap();

    assert_eq!(result.method, "GET");
    assert_eq!(result.url, "https://google.com");
    assert_eq!(result.headers.len(), 3);
    assert_eq!(result.body, "{}");
  }

  #[test]
  fn test_parse_http_request_without_body() {
    let input = "GET https://google.com\nheader1: value1\nheader2: value2\nheader3: value3";

    let result = http_section_parser().parse(input).into_result().unwrap();

    assert_eq!(result.method, "GET");
    assert_eq!(result.url, "https://google.com");
    assert_eq!(result.headers.len(), 3);
    assert_eq!(result.body, "");
  }
  #[test]
  fn test_parse_http_request_without_headers() {
    let input = "GET https://google.com\n\n{}";

    let result = http_section_parser().parse(input).into_result().unwrap();

    assert_eq!(result.method, "GET");
    assert_eq!(result.url, "https://google.com");
    assert_eq!(result.body, "{}");
  }

  #[test]
  fn test_parse_http_request_without_headers_and_body() {
    let input = "GET https://google.com";

    let result = http_section_parser().parse(input).into_result().unwrap();

    assert_eq!(result.method, "GET");
    assert_eq!(result.url, "https://google.com");
    assert_eq!(result.body, "");
  }
}
