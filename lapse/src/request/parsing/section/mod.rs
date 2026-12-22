pub mod graphql;
pub mod http;
pub mod multipart;
pub mod utils;

use chumsky::{prelude::*, text::whitespace};

use crate::request::{
  GraphQLRequest, HttpRequest, MultipartRequest,
  parsing::section::{
    graphql::graphql_section_parser, http::http_section_parser, multipart::multipart_section_parser,
  },
};

pub enum Section {
  GraphQL(GraphQLRequest),
  Http(HttpRequest),
  Multipart(MultipartRequest),
}

#[derive(PartialEq, Eq, Clone)]
pub enum SectionType {
  GraphQL,
  Http,
  Multipart,
}

pub fn section_parser<'a>() -> impl Parser<'a, &'a str, Section, extra::Err<Rich<'a, char>>> {
  let marked_http_parser = just("@http")
    .then_ignore(whitespace())
    .ignore_then(http_section_parser())
    .map(|req| Section::Http(req))
    .labelled("Http section");

  let marked_multipart_parser = just("@multipart")
    .then_ignore(whitespace())
    .ignore_then(multipart_section_parser())
    .map(|req| Section::Multipart(req))
    .labelled("Multipart section");

  let marked_graphql_parser = just("@graphql")
    .then_ignore(whitespace())
    .ignore_then(graphql_section_parser())
    .map(|req| Section::GraphQL(req))
    .labelled("GraphQL section");

  choice((
    marked_http_parser,
    marked_multipart_parser,
    marked_graphql_parser,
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
      Section::GraphQL(_) => panic!("Expected a http request"),
      Section::Multipart(_) => panic!("Expected a http request"),
      Section::Http(http_request) => http_request,
    };

    assert_eq!(request.method, "GET");
    assert_eq!(request.url, "https://google.com");
  }

  #[test]
  fn test_parse_multipart_section() {
    let input = include_str!("../../../../assets/sections/multipart.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::GraphQL(_) => panic!("Expected a multipart request"),
      Section::Http(_) => panic!("Expected a multipart request"),
      Section::Multipart(multipart) => multipart,
    };

    assert_eq!(request.url, "https://google.com");
  }
  #[test]
  fn test_parse_graphql_section() {
    let input = include_str!("../../../../assets/sections/graphql.ls");
    let result = section_parser().parse(input).into_result().unwrap();

    let request = match result {
      Section::Http(_) => panic!("Expected a graphql request"),
      Section::Multipart(_) => panic!("Expected a graphql request"),
      Section::GraphQL(graphql) => graphql,
    };

    assert_eq!(request.url, "https://google.com");
  }
}
