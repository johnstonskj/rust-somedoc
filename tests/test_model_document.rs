use somedoc::model::block::{
    BlockContent, FrontMatter, HasBlockContent, Heading, Paragraph, Quote, Table,
};
use somedoc::model::document::{Author, Copyright, Metadata, SimpleProperty};
use somedoc::model::inline::HasInlineContent;
use somedoc::model::{Document, HasInnerContent};

// ------------------------------------------------------------------------------------------------
// Document
// ------------------------------------------------------------------------------------------------

#[test]
fn test_default_document_is_empty() {
    let doc = Document::default();
    assert!(!doc.has_metadata());
    assert!(doc.metadata().is_empty());
    assert!(!doc.has_abstract());
    assert!(doc.abstract_block().is_none());
    assert!(!doc.has_inner());
}

#[test]
fn test_metadata_builders() {
    let mut doc = Document::default();
    let _ = doc
        .set_title("Title")
        .set_date("2020-11-08")
        .add_author(Author {
            name: "A".to_string(),
            email: None,
            organization: None,
        })
        .add_author_str("B", Some("b@example.org"), Some("Org"))
        .add_copyright(Copyright {
            year: 2020,
            organization: None,
            comment: None,
        })
        .add_copyright_str(2021, Some("Org"), Some("Comment"))
        .add_keywords(&["one".to_string()])
        .add_keywords_str(&["two", "three"])
        .add_metadata_property(SimpleProperty {
            key: "k1".to_string(),
            value: "v1".to_string(),
        })
        .add_metadata_property_str("k2", "v2");

    assert!(doc.has_metadata());
    assert_eq!(
        doc.metadata(),
        &vec![
            Metadata::Title("Title".to_string()),
            Metadata::Date("2020-11-08".to_string()),
            Metadata::Author(Author {
                name: "A".to_string(),
                email: None,
                organization: None,
            }),
            Metadata::Author(Author {
                name: "B".to_string(),
                email: Some("b@example.org".to_string()),
                organization: Some("Org".to_string()),
            }),
            Metadata::Copyright(Copyright {
                year: 2020,
                organization: None,
                comment: None,
            }),
            Metadata::Copyright(Copyright {
                year: 2021,
                organization: Some("Org".to_string()),
                comment: Some("Comment".to_string()),
            }),
            Metadata::Keywords(vec!["one".to_string()]),
            Metadata::Keywords(vec!["two".to_string(), "three".to_string()]),
            Metadata::Other(SimpleProperty {
                key: "k1".to_string(),
                value: "v1".to_string(),
            }),
            Metadata::Other(SimpleProperty {
                key: "k2".to_string(),
                value: "v2".to_string(),
            }),
        ]
    );
}

#[test]
fn test_abstract() {
    let mut doc = Document::default();
    let _ = doc.add_abstract(Paragraph::plain_str("An abstract."));
    assert!(doc.has_abstract());
    assert!(doc.abstract_block().is_some());
}

#[test]
fn test_block_content_into_document() {
    let doc: Document = BlockContent::ThematicBreak.into();
    assert_eq!(doc.inner().len(), 1);
    assert!(matches!(doc.inner()[0], BlockContent::ThematicBreak));
}

#[test]
fn test_inner_content_access() {
    let mut doc = Document::default();
    let _ = doc.add_thematic_break();
    doc.inner_mut().push(BlockContent::Comment("c".to_string()));
    assert_eq!(doc.inner().len(), 2);
    let inner = doc.into_inner();
    assert!(matches!(inner[1], BlockContent::Comment(_)));
}

// ------------------------------------------------------------------------------------------------
// HasBlockContent constructors and adders
// ------------------------------------------------------------------------------------------------

#[test]
fn test_has_block_content_constructors() {
    fn first(quote: Quote) -> BlockContent {
        quote.into_inner().remove(0)
    }
    assert!(matches!(
        first(HasBlockContent::from(BlockContent::ThematicBreak)),
        BlockContent::ThematicBreak
    ));
    assert!(matches!(
        first(Quote::comment("c".to_string())),
        BlockContent::Comment(_)
    ));
    assert!(matches!(
        first(Quote::front_matter(FrontMatter::Glossary)),
        BlockContent::FrontMatter(FrontMatter::Glossary)
    ));
    assert!(matches!(
        first(Quote::heading(Heading::section("h"))),
        BlockContent::Heading(_)
    ));
    assert!(matches!(
        first(Quote::image(
            somedoc::model::inline::Image::new("i.png").into()
        )),
        BlockContent::ImageBlock(_)
    ));
    assert!(matches!(
        first(Quote::math(somedoc::model::inline::Math::default().into())),
        BlockContent::MathBlock(_)
    ));
    assert!(matches!(
        first(Quote::list(Default::default())),
        BlockContent::List(_)
    ));
    assert!(matches!(
        first(Quote::definition_list(Default::default())),
        BlockContent::DefinitionList(_)
    ));
    assert!(matches!(
        first(Quote::formatted("f".into())),
        BlockContent::Formatted(_)
    ));
    assert!(matches!(
        first(Quote::code_block("c".into())),
        BlockContent::CodeBlock(_)
    ));
    assert!(matches!(
        first(Quote::paragraph(Paragraph::plain_str("p"))),
        BlockContent::Paragraph(_)
    ));
    assert!(matches!(
        first(Quote::block_quote(Quote::default())),
        BlockContent::Quote(_)
    ));
    assert!(matches!(
        first(Quote::table(Table::default())),
        BlockContent::Table(_)
    ));
    assert!(matches!(
        first(Quote::thematic_break()),
        BlockContent::ThematicBreak
    ));
}

// ------------------------------------------------------------------------------------------------
// Metadata
// ------------------------------------------------------------------------------------------------

fn full_author() -> Metadata {
    Metadata::Author(Author {
        name: "Jane".to_string(),
        email: Some("jane@example.org".to_string()),
        organization: Some("Example Inc".to_string()),
    })
}

fn full_copyright() -> Metadata {
    Metadata::Copyright(Copyright {
        year: 2020,
        organization: Some("Example Inc".to_string()),
        comment: Some("All rights reserved".to_string()),
    })
}

#[test]
fn test_metadata_keys() {
    assert_eq!(full_author().key(), "author");
    assert_eq!(full_copyright().key(), "copyright");
    assert_eq!(Metadata::Date("d".to_string()).key(), "date");
    assert_eq!(Metadata::Keywords(vec![]).key(), "keywords");
    assert_eq!(Metadata::Revision("r".to_string()).key(), "revision");
    assert_eq!(Metadata::Status("s".to_string()).key(), "status");
    assert_eq!(Metadata::Title("t".to_string()).key(), "title");
    assert_eq!(
        Metadata::Other(SimpleProperty {
            key: "subject".to_string(),
            value: "v".to_string()
        })
        .key(),
        "subject"
    );
}

#[test]
fn test_metadata_value_strings() {
    assert_eq!(
        full_author().value_string(),
        "Jane(jane@example.org) - Example Inc"
    );
    assert_eq!(
        Metadata::Author(Author {
            name: "Jane".to_string(),
            email: None,
            organization: None,
        })
        .value_string(),
        "Jane"
    );
    assert_eq!(
        full_copyright().value_string(),
        "2020 Example Inc. - All rights reserved."
    );
    assert_eq!(Metadata::Date("d".to_string()).value_string(), "d");
    assert_eq!(
        Metadata::Keywords(vec!["a".to_string(), "b".to_string()]).value_string(),
        "[a, b]"
    );
    assert_eq!(Metadata::Revision("1.0".to_string()).value_string(), "1.0");
    assert_eq!(
        Metadata::Status("draft".to_string()).value_string(),
        "draft"
    );
    assert_eq!(Metadata::Title("t".to_string()).value_string(), "t");
}

#[test]
fn test_metadata_yaml_strings() {
    assert_eq!(
        full_author().yaml_string(),
        "author:\n- name: Jane\n- email: jane@example.org\n- organization: Example Inc"
    );
    assert_eq!(
        Metadata::Author(Author {
            name: "Jane".to_string(),
            email: None,
            organization: None,
        })
        .yaml_string(),
        "author:\n- name: Jane"
    );
    assert_eq!(
        full_copyright().yaml_string(),
        "copyright:\n- year: 2020\n- organization: Example Inc\n- comment: All rights reserved"
    );
    assert_eq!(Metadata::Date("d".to_string()).yaml_string(), "date: d");
    assert_eq!(
        Metadata::Keywords(vec!["a".to_string(), "b".to_string()]).yaml_string(),
        "keywords: [a, b]"
    );
    assert_eq!(
        Metadata::Revision("1.0".to_string()).yaml_string(),
        "revision: 1.0"
    );
    assert_eq!(
        Metadata::Status("draft".to_string()).yaml_string(),
        "status: draft"
    );
    assert_eq!(Metadata::Title("t".to_string()).yaml_string(), "title: t");
    assert_eq!(
        Metadata::Other(SimpleProperty {
            key: "subject".to_string(),
            value: "v".to_string()
        })
        .yaml_string(),
        "subject: v"
    );
}
