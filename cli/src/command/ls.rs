use lapse::{
  Lapse,
  section::parsing::parse_document,
  tree::{TraverseEntryKind, Tree, resource::Resource},
};

use crate::command::{log::display::InlineDisplaySection, open_lapse};

fn output_documents_tree(lapse: &Lapse, root: &Tree) {
  root.traverse(String::default(), 0, &|entry| {
    let depth_spacing = " ".repeat(entry.depth);

    match entry.kind {
      TraverseEntryKind::Entry => {
        let raw_document = lapse.read_document(&entry.name)?;
        let parsed_sections = parse_document(&raw_document)?;

        let first_section = parsed_sections.into_iter().next().unwrap_or_default();
        let section_inline_representation = InlineDisplaySection(&first_section);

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
  let collection = lapse.get_resource_tree(Resource::Documents, path)?;

  output_documents_tree(&lapse, &collection);

  Ok(())
}
