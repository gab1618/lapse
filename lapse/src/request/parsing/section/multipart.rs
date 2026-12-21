use std::collections::HashMap;

use chumsky::{prelude::*, text::whitespace};

use crate::request::{MultipartRequest, MultipartRequestValue};

pub fn multipart_section_parser<'a>()
-> impl Parser<'a, &'a str, MultipartRequest, extra::Err<Rich<'a, char>>> {
  let url = any()
    .repeated()
    .at_least(1)
    .then_ignore(whitespace())
    .to_slice()
    .map(str::to_string);

  url
    .then(
      multipart_field_parser()
        .repeated()
        .collect::<HashMap<_, _>>(),
    )
    .map(|(url, fields)| MultipartRequest {
      url,
      body: fields,
      headers: Default::default(),
    })
}

fn multipart_field_parser<'a>()
-> impl Parser<'a, &'a str, (String, MultipartRequestValue), extra::Err<Rich<'a, char>>> {
  any()
    .repeated()
    .at_least(1)
    .to_slice()
    .map(str::to_string)
    .then_ignore(just(":"))
    .then(multipart_value_parser())
}

fn multipart_value_parser<'a>()
-> impl Parser<'a, &'a str, MultipartRequestValue, extra::Err<Rich<'a, char>>> {
  choice((
    just("\"").ignore_then(
      any()
        .repeated()
        .at_least(1)
        .to_slice()
        .map(|inner: &str| MultipartRequestValue::Text(inner.to_string()))
        .then_ignore(just("\"")),
    ),
    none_of("\"")
      .repeated()
      .at_least(1)
      .to_slice()
      .map(|inner: &str| MultipartRequestValue::File(inner.to_string()))
      .then_ignore(whitespace()),
  ))
}
