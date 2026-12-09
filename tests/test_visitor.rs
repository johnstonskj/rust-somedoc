use somedoc::error::Result;
use somedoc::model::block::{
    Alignment, Cell, CodeBlock, Column, DefinitionList, Formatted, FrontMatter, HasBlockContent,
    Heading, HeadingLevel, ImageBlock, Label, List, ListKind, MathBlock, Paragraph, Quote, Row,
    Table,
};
use somedoc::model::document::Metadata;
use somedoc::model::inline::{
    Character, HasInlineContent, HyperLink, Image, Math, Span, SpanStyle, Text,
};
use somedoc::model::visitor::{
    walk_document, BlockVisitor, DocumentVisitor, InlineVisitor, TableVisitor,
};
use somedoc::model::Document;
use std::cell::RefCell;
use std::str::FromStr;

pub mod common;

/// A document that contains every kind of block and inline content.
fn everything() -> Document {
    let mut table = Table::new(&[Column::from("a"), Column::from("b")]);
    table.add_row(Row::new(&[Cell::plain_str("1"), Cell::empty()]));

    let mut list = List::unordered();
    let _ = list
        .add_item_str("one")
        .add_sub_list(List::ordered().add_item_str("inner").clone());

    Document::default()
        .set_title("Title")
        .add_abstract(Paragraph::plain_str("Abstract."))
        .add_comment_str("comment")
        .add_front_matter(FrontMatter::TableOfContents)
        .add_heading(Heading::section("Heading"))
        .add_image(ImageBlock::from(Image::new("i.png")))
        .add_math(MathBlock::from(Math::from_str("x").unwrap()))
        .add_list(list)
        .add_definition_list(
            DefinitionList::default()
                .add_definition_from("term", "text".into())
                .clone(),
        )
        .add_formatted(Formatted::from("formatted"))
        .add_code_block(CodeBlock::with_language("code", "rust"))
        .add_paragraph(
            Paragraph::default()
                .add_link(HyperLink::external("https://example.org"))
                .add_image(Image::new("j.png"))
                .add_text(Text::new("text"))
                .add_math(Math::from_str("y").unwrap())
                .add_character(Character::EmDash)
                .add_line_break()
                .add_span(Span::bold_str("bold"))
                .clone(),
        )
        .add_block_quote(Quote::paragraph(Paragraph::plain_str("quoted")))
        .add_table(table)
        .add_thematic_break()
        .clone()
}

// ------------------------------------------------------------------------------------------------
// A visitor that relies entirely on the default trait methods.
// ------------------------------------------------------------------------------------------------

struct Defaults;

impl DocumentVisitor for Defaults {
    fn block_visitor(&self) -> Option<&dyn BlockVisitor> {
        Some(self)
    }
}

impl BlockVisitor for Defaults {
    fn table_visitor(&self) -> Option<&dyn TableVisitor> {
        Some(self)
    }
    fn inline_visitor(&self) -> Option<&dyn InlineVisitor> {
        Some(self)
    }
}

impl TableVisitor for Defaults {
    fn inline_visitor(&self) -> Option<&dyn InlineVisitor> {
        Some(self)
    }
}

impl InlineVisitor for Defaults {}

/// A visitor that implements nothing beyond the document level.
struct DocumentOnly;

impl DocumentVisitor for DocumentOnly {}

#[test]
fn test_default_visitor_methods() {
    assert!(walk_document(&everything(), &Defaults).is_ok());
}

#[test]
fn test_document_only_visitor() {
    assert!(walk_document(&everything(), &DocumentOnly).is_ok());
}

#[test]
fn test_default_visitors_with_shared_parts() {
    for part in &[
        common::parts::document_with_metadata,
        common::parts::nested_mixed_lists,
        common::parts::table_with_alignment_and_caption,
        common::parts::nested_block_quotes,
        common::parts::nested_text_styles,
    ] {
        assert!(walk_document(&part(), &Defaults).is_ok());
    }
}

// ------------------------------------------------------------------------------------------------
// A visitor that records the order of calls.
// ------------------------------------------------------------------------------------------------

#[derive(Default)]
struct Recorder(RefCell<Vec<String>>);

impl Recorder {
    fn push(&self, s: impl Into<String>) -> Result<()> {
        self.0.borrow_mut().push(s.into());
        Ok(())
    }
    fn events(&self) -> Vec<String> {
        self.0.borrow().clone()
    }
}

impl DocumentVisitor for Recorder {
    fn start_document(&self) -> Result<()> {
        self.push("start_document")
    }
    fn start_metadata(&self) -> Result<()> {
        self.push("start_metadata")
    }
    fn metadata(&self, metadatum: &Metadata) -> Result<()> {
        self.push(format!("metadata:{}", metadatum.key()))
    }
    fn end_metadata(&self) -> Result<()> {
        self.push("end_metadata")
    }
    fn block_visitor(&self) -> Option<&dyn BlockVisitor> {
        Some(self)
    }
    fn end_document(&self) -> Result<()> {
        self.push("end_document")
    }
}

impl BlockVisitor for Recorder {
    fn start_abstract(&self) -> Result<()> {
        self.push("start_abstract")
    }
    fn end_abstract(&self) -> Result<()> {
        self.push("end_abstract")
    }
    fn comment(&self, value: &str) -> Result<()> {
        self.push(format!("comment:{}", value))
    }
    fn start_heading(&self, level: &HeadingLevel, _: &Option<Label>) -> Result<()> {
        self.push(format!("start_heading:{:?}", level))
    }
    fn end_heading(&self, _: &HeadingLevel, _: &Option<Label>) -> Result<()> {
        self.push("end_heading")
    }
    fn start_list(&self, kind: &ListKind, _: &Option<Label>) -> Result<()> {
        self.push(format!("start_list:{:?}", kind))
    }
    fn end_list(&self, _: &ListKind, _: &Option<Label>) -> Result<()> {
        self.push("end_list")
    }
    fn start_list_item(&self, _: &Option<Label>) -> Result<()> {
        self.push("start_list_item")
    }
    fn end_list_item(&self, _: &Option<Label>) -> Result<()> {
        self.push("end_list_item")
    }
    fn start_definition(&self, term: &str, _: &Option<Label>) -> Result<()> {
        self.push(format!("start_definition:{}", term))
    }
    fn end_definition(&self, _: &str, _: &Option<Label>) -> Result<()> {
        self.push("end_definition")
    }
    fn code_block(
        &self,
        _: &str,
        language: &Option<String>,
        _: &Option<somedoc::model::block::Caption>,
        _: &Option<Label>,
    ) -> Result<()> {
        self.push(format!("code_block:{}", language.as_deref().unwrap_or("")))
    }
    fn start_paragraph(&self, alignment: &Alignment, _: &Option<Label>) -> Result<()> {
        self.push(format!("start_paragraph:{:?}", alignment))
    }
    fn end_paragraph(&self, _: &Alignment, _: &Option<Label>) -> Result<()> {
        self.push("end_paragraph")
    }
    fn start_quote(&self, _: &Option<Label>) -> Result<()> {
        self.push("start_quote")
    }
    fn end_quote(&self, _: &Option<Label>) -> Result<()> {
        self.push("end_quote")
    }
    fn thematic_break(&self) -> Result<()> {
        self.push("thematic_break")
    }
    fn table_visitor(&self) -> Option<&dyn TableVisitor> {
        Some(self)
    }
    fn inline_visitor(&self) -> Option<&dyn InlineVisitor> {
        Some(self)
    }
}

impl TableVisitor for Recorder {
    fn start_table(
        &self,
        _: &Option<somedoc::model::block::Caption>,
        _: &Option<Label>,
    ) -> Result<()> {
        self.push("start_table")
    }
    fn table_header_cell(&self, column: &Column, idx: usize) -> Result<()> {
        self.push(format!("header:{}:{}", idx, column.text()))
    }
    fn start_table_row(&self, row: usize) -> Result<()> {
        self.push(format!("start_row:{}", row))
    }
    fn start_table_cell(&self, idx: usize, _: &Option<Label>) -> Result<()> {
        self.push(format!("start_cell:{}", idx))
    }
    fn end_table(
        &self,
        _: &Option<somedoc::model::block::Caption>,
        _: &Option<Label>,
    ) -> Result<()> {
        self.push("end_table")
    }
    fn inline_visitor(&self) -> Option<&dyn InlineVisitor> {
        Some(self)
    }
}

impl InlineVisitor for Recorder {
    fn text(&self, value: &Text) -> Result<()> {
        self.push(format!("text:{}", value.inner()))
    }
    fn start_span(&self, styles: &[SpanStyle]) -> Result<()> {
        self.push(format!("start_span:{:?}", styles))
    }
    fn end_span(&self, _: &[SpanStyle]) -> Result<()> {
        self.push("end_span")
    }
}

#[test]
fn test_visit_order() {
    let recorder = Recorder::default();
    walk_document(&everything(), &recorder).unwrap();
    assert_eq!(
        recorder.events(),
        vec![
            "start_document",
            "start_metadata",
            "metadata:title",
            "end_metadata",
            "start_abstract",
            "start_span:[Plain]",
            "text:Abstract.",
            "end_span",
            "end_abstract",
            "comment:comment",
            "start_heading:Section",
            "text:Heading",
            "end_heading",
            "start_list:Unordered",
            "start_list_item",
            "text:one",
            "end_list_item",
            "start_list:Ordered",
            "start_list_item",
            "text:inner",
            "end_list_item",
            "end_list",
            "end_list",
            "start_definition:term",
            "text:text",
            "end_definition",
            "code_block:rust",
            "start_paragraph:Left",
            "text:text",
            // `Span::bold_str` wraps the styled span in an un-styled outer span.
            "start_span:[]",
            "start_span:[Bold]",
            "text:bold",
            "end_span",
            "end_span",
            "end_paragraph",
            "start_quote",
            "start_paragraph:Left",
            "start_span:[Plain]",
            "text:quoted",
            "end_span",
            "end_paragraph",
            "end_quote",
            "start_table",
            "header:0:a",
            "header:1:b",
            "start_row:0",
            "start_cell:0",
            "start_span:[Plain]",
            "text:1",
            "end_span",
            "start_cell:1",
            "end_table",
            "thematic_break",
            "end_document",
        ]
    );
}
