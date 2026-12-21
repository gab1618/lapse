use chumsky::prelude::*;

use crate::request::GraphQLRequest;

pub fn graphql_section_parser<'a>()
-> impl Parser<'a, &'a str, GraphQLRequest, extra::Err<Rich<'a, char>>> {
  todo()
}
