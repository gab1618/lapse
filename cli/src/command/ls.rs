use lapse::{
  Lapse,
  request::parsing::section::{Section, parse_section},
  tree::{TraverseEntryKind, Tree, resource::Resource},
};

use colored::{Color, Colorize as _};

use crate::command::{log::display::method_color, open_lapse};

fn output_requests_tree(lapse: &Lapse, root: &Tree) {
  root.traverse(String::default(), 0, &|entry| {
    let depth_spacing = " ".repeat(entry.depth);

    match entry.kind {
      TraverseEntryKind::Entry => {
        let raw_section = lapse.read_request_file(&entry.name)?;
        let parsed_section = parse_section(&raw_section)?;

        // TODO: empty sections should either render differently, or not render at all. Current
        // implementation assumes method + url, which won't be always true for all sections
        let (method, url) = match parsed_section {
          Section::Http(http_request) => (http_request.method, http_request.url),
          Section::Multipart(multipart_request) => ("MULTIPART".to_string(), multipart_request.url),
          Section::Empty => ("EMPTY SECTION".to_string(), "EMPTY SECTION".to_string()),
        };

        println!(
          "{}{} {} {}",
          depth_spacing,
          entry.name,
          method.color(method_color(&method)),
          url.color(Color::Black)
        );
      }
      TraverseEntryKind::Subtree => {
        println!("{}{}", depth_spacing, entry.name);
      }
    }

    crate::Result::Ok(())
  });
}

pub fn ls(path: Option<String>) -> crate::Result<()> {
  let lapse = open_lapse()?;
  let collection = lapse.get_resource_tree(Resource::Requests, path)?;

  output_requests_tree(&lapse, &collection);

  Ok(())
}
