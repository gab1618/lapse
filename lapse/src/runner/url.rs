use chumsky::{prelude::*, text::whitespace};

use crate::section::error::SectionError;

struct StructuredUrl {
  uri: String,
  scheme: Option<String>,
}

pub fn ensure_url_scheme(default_scheme: &str, url: &str) -> crate::Result<String> {
  let parsed_url = url_parser().parse(url).into_result().map_err(|mut errs| {
    let last_err = errs.pop().expect("At least one error");

    SectionError::ParseUrl(last_err.into_reason().to_string())
  })?;

  let scheme = parsed_url
    .scheme
    .as_ref()
    .map(|inner| inner.as_str())
    .unwrap_or(default_scheme);
  Ok(format!("{}{}", scheme, parsed_url.uri))
}

fn url_parser<'a>() -> impl Parser<'a, &'a str, StructuredUrl, extra::Err<Rich<'a, char>>> {
  let scheme = none_of(":/")
    .repeated()
    .then(just("://"))
    .to_slice()
    .map(str::to_string);

  scheme
    .or_not()
    .then(
      any()
        .filter(|c: &char| !c.is_whitespace())
        .repeated()
        .then_ignore(whitespace())
        .to_slice()
        .map(str::to_string),
    )
    .map(|(scheme, url)| StructuredUrl { uri: url, scheme })
}

#[cfg(test)]
mod test {
  use super::*;
  #[test]
  fn test_ensure_scheme_complete_url() {
    let input = "https://google.com";
    let ensured = ensure_url_scheme("http://", input).unwrap();
    assert_eq!(ensured, "https://google.com");
  }

  #[test]
  fn test_ensure_scheme_incomplete_url() {
    let input = "google.com";
    let ensured = ensure_url_scheme("http://", input).unwrap();
    assert_eq!(ensured, "http://google.com");
  }
}
