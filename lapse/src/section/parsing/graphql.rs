use chumsky::{prelude::*, text::inline_whitespace};

use crate::section::graphql::GraphQLRequest;

pub fn graphql_section_parser<'a>()
-> impl Parser<'a, &'a str, GraphQLRequest, extra::Err<Rich<'a, char>>> {
  todo()
}

fn graphql_query_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  graphql_ident_parser()
    .labelled("Query type")
    .then_ignore(inline_whitespace())
    .then(graphql_ident_parser().labelled("Query name"))
    .to_slice()
    .map(str::to_string)
}

fn graphql_args_scope_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  todo()
}

fn graphql_ident_parser<'a>() -> impl Parser<'a, &'a str, String, extra::Err<Rich<'a, char>>> {
  none_of("(){} ").repeated().to_slice().map(str::to_string)
}

#[cfg(test)]
mod test {
  #[test]
  fn test_parse_complete_query() {}
}
