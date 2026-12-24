use lapse::{
  Lapse,
  request::parsing::section::parse_section,
  tree::{TraverseEntryKind, Tree, resource::Resource},
};

use crate::command::{log::display::InlineDisplaySection, open_lapse};

fn output_requests_tree(lapse: &Lapse, root: &Tree) {
  root.traverse(String::default(), 0, &|entry| {
    let depth_spacing = " ".repeat(entry.depth);

    match entry.kind {
      TraverseEntryKind::Entry => {
        let raw_section = lapse.read_request_file(&entry.name)?;
        let parsed_section = parse_section(&raw_section)?;

        let section_inline_representation = InlineDisplaySection(&parsed_section);

        println!(
          "{}{} {}",
          depth_spacing, entry.name, section_inline_representation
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
