use somedoc::model::block::{
    Alignment, BlockContent, Caption, Cell, CodeBlock, Column, Definition, DefinitionList,
    Formatted, HasAlignment, HasCaption, HasLabel, Heading, HeadingLevel, ImageBlock, Item, Label,
    List, ListItem, ListKind, MathBlock, Paragraph, Quote, Row, Table,
};
use somedoc::model::inline::{Character, HasInlineContent, Image, InlineContent, Math};
use somedoc::model::HasInnerContent;
use std::convert::TryFrom;
use std::str::FromStr;

fn label(s: &str) -> Label {
    Label::from_str(s).unwrap()
}

// ------------------------------------------------------------------------------------------------
// Alignment
// ------------------------------------------------------------------------------------------------

#[test]
fn test_alignment_setters() {
    let mut para = Paragraph::default();
    assert_eq!(para.alignment(), &Alignment::Left);
    assert_eq!(para.set_right_aligned().alignment(), &Alignment::Right);
    assert_eq!(para.set_left_aligned().alignment(), &Alignment::Left);
    assert_eq!(para.set_ragged_left().alignment(), &Alignment::Right);
    assert_eq!(para.set_ragged_right().alignment(), &Alignment::Left);
    assert_eq!(para.set_centered().alignment(), &Alignment::Centered);
    assert_eq!(para.set_justified().alignment(), &Alignment::Justified);
}

#[test]
fn test_paragraph_with_alignment() {
    let para = Paragraph::with_alignment("text", Alignment::Centered);
    assert_eq!(para.alignment(), &Alignment::Centered);
    assert_eq!(para.unformatted_string(), "text");
}

// ------------------------------------------------------------------------------------------------
// Labels and captions (via the macro-generated trait impls)
// ------------------------------------------------------------------------------------------------

#[test]
fn test_label_set_and_unset() {
    let mut para = Paragraph::default();
    assert!(!para.has_label());
    let _ = para.set_label(label("p1"));
    assert!(para.has_label());
    assert_eq!(para.label(), &Some(label("p1")));
    let _ = para.unset_label();
    assert!(!para.has_label());
    assert_eq!(para.label(), &None);
}

#[test]
fn test_caption_set_and_unset() {
    let mut code = CodeBlock::from("x");
    assert!(!code.has_caption());
    let _ = code.set_caption(Caption::from("cap"));
    assert!(code.has_caption());
    assert_eq!(code.caption().as_ref().unwrap().inner(), "cap");
    let _ = code.unset_caption();
    assert!(!code.has_caption());
}

// ------------------------------------------------------------------------------------------------
// Headings
// ------------------------------------------------------------------------------------------------

#[test]
fn test_heading_levels() {
    let headings = vec![
        (Heading::section("h"), HeadingLevel::Section),
        (Heading::sub_section("h"), HeadingLevel::SubSection),
        (Heading::sub_sub_section("h"), HeadingLevel::SubSubSection),
        (
            Heading::sub_sub_sub_section("h"),
            HeadingLevel::SubSubSubSection,
        ),
        (
            Heading::sub_sub_sub_sub_section("h"),
            HeadingLevel::SubSubSubSubSection,
        ),
        (
            Heading::sub_sub_sub_sub_sub_section("h"),
            HeadingLevel::SubSubSubSubSubSection,
        ),
        (
            Heading::sub_sub_sub_sub_sub_sub_section("h"),
            HeadingLevel::SubSubSubSubSubSubSection,
        ),
    ];
    for (i, (heading, level)) in headings.iter().enumerate() {
        assert_eq!(heading.level(), level);
        assert_eq!(heading.level_as_u8() as usize, i + 1);
        assert_eq!(HeadingLevel::try_from(i as u8 + 1).unwrap(), *level);
    }
}

#[test]
fn test_heading_level_try_from_out_of_range() {
    assert!(HeadingLevel::try_from(0).is_err());
    assert!(HeadingLevel::try_from(8).is_err());
}

#[test]
fn test_heading_default_and_set_level() {
    let mut heading = Heading::default();
    assert_eq!(heading.level(), &HeadingLevel::Section);
    assert!(!heading.has_inner());
    let _ = heading.set_level(HeadingLevel::SubSection);
    assert_eq!(heading.level(), &HeadingLevel::SubSection);
    let heading = Heading::new("text", HeadingLevel::SubSubSection);
    assert_eq!(heading.unformatted_string(), "text");
}

// ------------------------------------------------------------------------------------------------
// Lists
// ------------------------------------------------------------------------------------------------

#[test]
fn test_list_kinds() {
    assert_eq!(List::default().kind(), &ListKind::Unordered);
    assert!(List::ordered().is_ordered());
    assert!(!List::ordered().is_unordered());
    assert!(List::unordered().is_unordered());
    assert_eq!(List::new(ListKind::Ordered).kind(), &ListKind::Ordered);
}

#[test]
fn test_list_items() {
    let mut list = List::unordered();
    assert!(!list.has_inner());
    let _ = list
        .add_item(Item::plain_str("one"))
        .add_item_str("two")
        .add_item_from(InlineContent::LineBreak)
        .add_sub_list(List::ordered());
    assert!(list.has_inner());
    assert_eq!(list.inner().len(), 4);
    assert!(list.inner()[0].is_item());
    assert!(!list.inner()[0].is_sub_list());
    assert!(list.inner()[3].is_sub_list());
    assert!(ListItem::from(Item::default()).is_item());
    assert!(ListItem::from(List::default()).is_sub_list());
}

// ------------------------------------------------------------------------------------------------
// Definition lists
// ------------------------------------------------------------------------------------------------

#[test]
fn test_definition_list() {
    let mut list = DefinitionList::default();
    assert!(!list.has_inner());
    let _ = list
        .add_definition(Definition::new("a", "A".into()))
        .add_definition_from("b", "B".into());
    assert!(list.has_inner());
    assert_eq!(list.inner().len(), 2);
    assert_eq!(list.inner()[1].term(), "b");
    assert_eq!(list.inner()[1].text().unformatted_string(), "B");
}

// ------------------------------------------------------------------------------------------------
// Code and formatted blocks
// ------------------------------------------------------------------------------------------------

#[test]
fn test_code_block() {
    let mut code = CodeBlock::from("one".to_string());
    assert_eq!(code.code(), "one");
    assert_eq!(code.language(), &None);
    let _ = code.set_code("two").set_language("rust");
    assert_eq!(code.code(), "two");
    assert_eq!(code.language(), &Some("rust".to_string()));
    let _ = code.unset_language();
    assert_eq!(code.language(), &None);
    let code = CodeBlock::with_language("x", "sql");
    assert_eq!(code.language(), &Some("sql".to_string()));
    let block: BlockContent = code.into();
    assert!(matches!(block, BlockContent::CodeBlock(_)));
}

#[test]
fn test_formatted() {
    let formatted = Formatted::from("  pre".to_string());
    assert_eq!(formatted.inner(), "  pre");
    assert_eq!(Formatted::from("x").into_inner(), "x");
}

// ------------------------------------------------------------------------------------------------
// Image and math blocks
// ------------------------------------------------------------------------------------------------

#[test]
fn test_image_block() {
    let block = ImageBlock::from("a.png".to_string());
    assert_eq!(block.inner().inner(), "a.png");
    assert!(!block.has_caption());
    let block = ImageBlock::with_caption(Image::new("b.png"), Caption::from("cap"));
    assert_eq!(block.caption().as_ref().unwrap().inner(), "cap");
    let block = ImageBlock::with_caption_str(Image::new("c.png"), "cap2");
    assert_eq!(block.caption().as_ref().unwrap().inner(), "cap2");
    let content: BlockContent = Image::new("d.png").into();
    assert!(matches!(content, BlockContent::ImageBlock(_)));
}

#[test]
fn test_math_block() {
    let math = Math::from_str("x=1").unwrap();
    let block = MathBlock::from(math.clone());
    assert_eq!(block.inner().inner(), "x=1");
    assert!(!block.has_caption());
    let block = MathBlock::with_caption(math.clone(), Caption::from("cap"));
    assert_eq!(block.caption().as_ref().unwrap().inner(), "cap");
    let block = MathBlock::with_caption_str(math.clone(), "cap2");
    assert_eq!(block.caption().as_ref().unwrap().inner(), "cap2");
    let content: BlockContent = math.into();
    assert!(matches!(content, BlockContent::MathBlock(_)));
}

// ------------------------------------------------------------------------------------------------
// Quotes
// ------------------------------------------------------------------------------------------------

#[test]
fn test_quote() {
    let quote = <Quote as From<BlockContent>>::from(BlockContent::ThematicBreak);
    assert_eq!(quote.inner().len(), 1);
    let content: BlockContent = quote.into();
    assert!(matches!(content, BlockContent::Quote(_)));
}

// ------------------------------------------------------------------------------------------------
// Tables
// ------------------------------------------------------------------------------------------------

#[test]
fn test_table_columns() {
    let mut table = Table::default();
    assert!(!table.has_columns());
    assert!(!table.has_rows());
    table.add_column(Column::from("a"));
    table.add_columns(&[
        Column::from("b".to_string()),
        Column::from(("c", Alignment::Right)),
        Column::from(&("d", Alignment::Centered)),
    ]);
    assert!(table.has_columns());
    let columns = table.columns();
    assert_eq!(columns.len(), 4);
    assert_eq!(columns[0].text(), "a");
    assert_eq!(columns[1].alignment(), &Alignment::Left);
    assert_eq!(columns[2].alignment(), &Alignment::Right);
    assert_eq!(columns[3].text(), "d");
    assert_eq!(columns[3].alignment(), &Alignment::Centered);
}

#[test]
fn test_table_rows() {
    let mut table = Table::new(&[Column::new("a"), Column::new("b")]);
    table.add_row(Row::new(&[Cell::plain_str("1"), Cell::plain_str("2")]));
    table.add_rows(&[
        Row::from(vec![Cell::plain_str("3")]),
        Row::new(&[]).add_cell(Cell::skip()).clone(),
    ]);
    assert!(table.has_rows());
    assert_eq!(table.rows().len(), 3);
    assert_eq!(table.rows()[0].cells().len(), 2);
    let mut row = Row::new(&[]);
    let _ = row.add_cells(&[Cell::empty(), Cell::skip()]);
    assert_eq!(row.cells().len(), 2);
}

#[test]
fn test_table_cells() {
    assert!(!Cell::skip().has_inner());
    assert!(!Cell::default().has_inner());
    let empty = Cell::empty();
    assert_eq!(empty.inner().len(), 1);
    assert!(matches!(
        empty.inner()[0],
        InlineContent::Character(Character::NonBreakSpace)
    ));
}

#[test]
fn test_table_into_block() {
    let content: BlockContent = Table::default().into();
    assert!(matches!(content, BlockContent::Table(_)));
}
