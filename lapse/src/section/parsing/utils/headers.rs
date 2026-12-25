use chumsky::{prelude::*, text::inline_whitespace};

use crate::section::headers::{SectionRequestHeader, SectionRequestHeaders};

use super::breakline::breakline_parser;

pub fn headers_http_parser<'a>()
-> impl Parser<'a, &'a str, SectionRequestHeaders, extra::Err<Rich<'a, char>>> {
  header_line_parser()
    .separated_by(breakline_parser())
    .at_least(1)
    .collect::<Vec<_>>()
    .map(SectionRequestHeaders)
    .labelled("Headers")
}

fn header_line_parser<'a>()
-> impl Parser<'a, &'a str, SectionRequestHeader, extra::Err<Rich<'a, char>>> {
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
    .map(|(name, value)| SectionRequestHeader { name, value })
    .labelled("Header line")
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  fn test_header_line_parse() {
    let input = "content-type: application/json";
    let SectionRequestHeader { name, value } = header_line_parser().parse(input).unwrap();
    assert_eq!(name, "content-type");
    assert_eq!(value, "application/json");
  }

  #[test]
  fn test_parse_headers() {
    let input = "header1: value1\nheader2: value2\nheader3: value3";

    let result = headers_http_parser().parse(input).into_result().unwrap();
    assert_eq!(result.len(), 3);
    assert_eq!(result.get("header1").pop().unwrap(), "value1");
    assert_eq!(result.get("header2").pop().unwrap(), "value2");
    assert_eq!(result.get("header3").pop().unwrap(), "value3");
  }
}
