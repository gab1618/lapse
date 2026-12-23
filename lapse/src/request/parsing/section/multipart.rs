use std::collections::HashMap;

use chumsky::{prelude::*, text::inline_whitespace};

use crate::request::{
  MultipartRequest, MultipartRequestValue,
  parsing::section::utils::{breakline::breakline_parser, headers::headers_http_parser},
};

pub fn multipart_section_parser<'a>()
-> impl Parser<'a, &'a str, MultipartRequest, extra::Err<Rich<'a, char>>> {
  let url = any()
    .filter(|c: &char| !c.is_whitespace())
    .repeated()
    .at_least(1)
    .to_slice()
    .map(str::to_string)
    .then_ignore(breakline_parser())
    .labelled("Url");

  url
    .then(headers_http_parser().or_not())
    .map(|(url, headers)| MultipartRequest {
      url,
      body: Default::default(),
      headers: headers.unwrap_or_default(),
    })
    .labelled("H")
    .then_ignore(breakline_parser())
    .then(
      multipart_field_parser()
        .repeated()
        .collect::<HashMap<_, _>>()
        .then_ignore(choice((breakline_parser(), end()))),
    )
    .map(|(mut req, fields)| {
      req.body = fields;
      req
    })
}

fn multipart_field_parser<'a>()
-> impl Parser<'a, &'a str, (String, MultipartRequestValue), extra::Err<Rich<'a, char>>> {
  let field_name = none_of(":")
    .repeated()
    .at_least(1)
    .to_slice()
    .map(str::to_string);

  field_name
    .then_ignore(just(":"))
    .then_ignore(inline_whitespace().or_not())
    .then(multipart_value_parser())
}

fn string_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  just('"').ignore_then(
    none_of("\"")
      .repeated()
      .at_least(1)
      .to_slice()
      .map(str::to_string)
      .then_ignore(just('"')),
  )
}

fn multipart_value_parser<'a>()
-> impl Parser<'a, &'a str, MultipartRequestValue, extra::Err<Rich<'a, char>>> {
  let string_variant =
    string_parser().map(|inner| MultipartRequestValue::Text(inner.trim().to_string()));

  let file_parser = none_of("\"")
    .repeated()
    .at_least(1)
    .to_slice()
    .map(|inner: &str| MultipartRequestValue::File(inner.trim().to_string()));

  choice((string_variant, file_parser))
}

#[cfg(test)]
mod test {
  use chumsky::Parser;

  use super::*;

  #[test]
  fn test_parse_single_multipart_field() {
    let input = "photo: ./cover.png";
    let (name, value) = multipart_field_parser().parse(input).into_result().unwrap();

    assert_eq!(name, "photo");
    assert_eq!(
      value,
      MultipartRequestValue::File("./cover.png".to_string())
    );
  }

  #[test]
  fn test_parse_text_multipart_field() {
    let input = r#"name: "John""#;
    let (name, value) = multipart_field_parser().parse(input).into_result().unwrap();

    assert_eq!(name, "name");
    assert_eq!(value, MultipartRequestValue::Text("John".to_string()));
  }
}
