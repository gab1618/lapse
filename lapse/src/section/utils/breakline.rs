use chumsky::prelude::*;

pub fn breakline_parser<'a>() -> impl Parser<'a, &'a str, (), extra::Err<Rich<'a, char>>> {
  choice((just("\r\n"), just("\n"))).ignored()
}
