use chumsky::prelude::*;

use crate::section::graphql::GraphQLRequest;

pub fn graphql_section_parser<'a>()
-> impl Parser<'a, &'a str, GraphQLRequest, extra::Err<Rich<'a, char>>> {
  todo()
}

#[cfg(test)]
mod test {
  #[test]
  fn test_parse_simple_query() {}
}
