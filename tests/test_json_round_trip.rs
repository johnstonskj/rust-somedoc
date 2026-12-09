use pretty_assertions::assert_eq;
use somedoc::model::document::Metadata;
use somedoc::model::{Document, HasInnerContent};
use somedoc::read::{from_reader, from_str};
use somedoc::write::{write_document_to_string, OutputFormat};

pub mod common;

// ------------------------------------------------------------------------------------------------
// Round-trip: write -> read -> write must produce identical JSON.
// ------------------------------------------------------------------------------------------------

fn assert_round_trips(part_fn: impl Fn() -> Document) {
    let first = write_document_to_string(&part_fn(), OutputFormat::Json).unwrap();
    let read = from_str(&first).unwrap();
    let second = write_document_to_string(&read, OutputFormat::Json).unwrap();
    assert_eq!(first, second);
}

macro_rules! round_trip_tests {
    ($($name:ident),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                assert_round_trips(common::parts::$name);
            }
        )*
    };
}

round_trip_tests!(
    empty_document,
    document_with_title,
    document_with_heading,
    document_with_labeled_heading,
    document_with_headings,
    document_with_front_matter,
    document_with_metadata,
    paragraph_alignment,
    ordered_list,
    labeled_ordered_list,
    unordered_list,
    nested_ordered_list,
    nested_unordered_list,
    nested_mixed_lists,
    definition_list,
    image_block,
    image_block_with_label_and_caption,
    math_block,
    math_block_with_label_and_caption,
    block_quote,
    nested_block_quotes,
    text_styles,
    nested_text_styles,
    hyper_links,
    complex_paragraph,
    comment_and_thematic_break,
    code_blocks,
    simple_table,
    table_with_alignment_and_caption,
    table_with_empty_cells,
    inline_images,
    inline_math,
    characters,
    labeled_paragraph,
);

#[test]
fn skos() {
    assert_round_trips(common::skos::document);
}

// ------------------------------------------------------------------------------------------------
// Reader API
// ------------------------------------------------------------------------------------------------

#[test]
fn test_from_reader() {
    let json =
        write_document_to_string(&common::parts::document_with_metadata(), OutputFormat::Json)
            .unwrap();
    let doc = from_reader(json.as_bytes()).unwrap();
    assert_eq!(doc.metadata().len(), 9);
    assert_eq!(
        doc.metadata()[0],
        Metadata::Title("Test Document".to_string())
    );
    assert_eq!(doc.inner().len(), 1);
}

#[test]
fn test_from_str_invalid_json() {
    assert!(from_str("").is_err());
    assert!(from_str("{").is_err());
    assert!(from_str("[]").is_err());
}

#[test]
fn test_from_str_missing_content() {
    assert!(from_str(r#"{"version":"0.0.0"}"#).is_err());
}

#[test]
fn test_from_reader_invalid_json() {
    assert!(from_reader("not json".as_bytes()).is_err());
}
