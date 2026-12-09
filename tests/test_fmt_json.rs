use somedoc::model::Document;
use somedoc::write::OutputFormat;

pub mod common;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[inline]
fn assert_json_eq(part_fn: impl Fn() -> Document, expected: &str) {
    let expected = format!("{{\"version\":\"{}\",{}", VERSION, expected);
    common::assert_serialized_eq(&part_fn(), OutputFormat::Json, &expected)
}

#[test]
fn test_skos() {
    assert_json_eq(
        common::skos::document,
        r###""metadata":[{"Title":"Scheme: Clothing shapes, patterns, and details"},{"Author":{"name":"Simon"}}],"content":[{"Heading":{"level":"Section","inner":[{"Text":"Scheme: Clothing shapes, patterns, and details"}]}},{"Comment":"TODO:\n- more nested lists\n- tables"},{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"Terms commonly used to describe fashion items. It includes terms for outline, fit, elements, detailing, and patterns."}],"styles":["Italic"]}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"HyperLink":{"target":{"External":"http://amazon.com/vocabulary/fashion-design#DesignScheme"}}}],"alignment":"Left"}},{"Heading":{"label":"Labels","level":"SubSection","inner":[{"Text":"Labels"}]}},{"Quote":{"content":[{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"skos:prefLabel"}],"styles":["Bold"]}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"skos:altLabel"}],"styles":["Bold"]}}],"alignment":"Left"}}]}},{"Table":{"columns":[{"text":"Label text","alignment":"Left"},{"text":"Language","alignment":"Left"}],"rows":[{"cells":[{"inner":[{"Text":"Clothing shapes, patterns, and details"}]},{"inner":[{"Span":{"inner":[{"Text":"en"}],"styles":["Bold"]}}]}]}],"caption":"Other labels"}},{"Heading":{"label":"Other_Properties","level":"SubSection","inner":[{"Text":"Other Properties"}]}},"ThematicBreak",{"Paragraph":{"inner":[{"Text":"Jump to: "},{"HyperLink":{"target":{"Internal":"Concepts_Hierarchy"},"caption":"Concepts Hierarchy"}},{"Text":" | "},{"HyperLink":{"target":{"Internal":"Concepts"},"caption":"Concepts"}},{"Text":" | "},{"HyperLink":{"target":{"Internal":"Collections"},"caption":"Collections"}},{"Text":" | "},{"HyperLink":{"target":{"Internal":"Appendix_-_RDF"},"caption":"Appendix - RDF"}}],"alignment":"Left"}},"ThematicBreak",{"Heading":{"label":"Concept_Hierarchy","level":"SubSection","inner":[{"Text":"Concept Hierarchy"}]}},{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Span":{"inner":[{"Text":"First item"}],"styles":["Bold"]}}]}}]}},{"Item":{"inner":[{"Text":"Second item"}]}},{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Span":{"inner":[{"Text":"Third item"}],"styles":["Italic"]}}]}}]}}]}},{"Item":{"inner":[{"Text":"First item"}]}}]}},{"Heading":{"label":"Appendix_-_RDF","level":"SubSection","inner":[{"Text":"Appendix - RDF"}]}},{"CodeBlock":{"code":"@prefix foo: <...>\nfoo:bar foo:baz 12.","language":"turtle"}},{"Formatted":{"inner":"@prefix foo: <...>\nfoo:bar foo:baz 12."}}]}"###,
    );
}

#[test]
fn test_empty_document() {
    assert_json_eq(common::parts::empty_document, r###""content":[]}"###);
}

#[test]
fn test_document_with_title() {
    assert_json_eq(
        common::parts::document_with_title,
        r###""metadata":[{"Title":"Test Document"}],"content":[]}"###,
    );
}

#[test]
fn test_document_with_heading() {
    assert_json_eq(
        common::parts::document_with_heading,
        r###""content":[{"Heading":{"level":"Section","inner":[{"Text":"Test Document"}]}}]}"###,
    );
}

#[test]
fn test_document_with_labeled_heading() {
    assert_json_eq(
        common::parts::document_with_labeled_heading,
        r###""content":[{"Heading":{"label":"Test_Document","level":"Section","inner":[{"Text":"Test Document"}]}}]}"###,
    );
}

#[test]
fn test_document_with_headings() {
    assert_json_eq(
        common::parts::document_with_headings,
        r###""content":[{"Heading":{"level":"Section","inner":[{"Text":"Section"}]}},{"Heading":{"level":"SubSection","inner":[{"Text":"Sub-section"}]}},{"Heading":{"level":"SubSubSection","inner":[{"Text":"Sub-sub-section"}]}},{"Heading":{"level":"SubSubSubSection","inner":[{"Text":"Sub-sub-sub-section"}]}},{"Heading":{"level":"SubSubSubSubSection","inner":[{"Text":"Sub-sub-sub-sub-section"}]}},{"Heading":{"level":"SubSubSubSubSubSection","inner":[{"Text":"Sub-sub-sub-sub-sub-section"}]}},{"Heading":{"level":"SubSubSubSubSubSubSection","inner":[{"Text":"Sub-sub-sub-sub-sub-sub-section"}]}}]}"###,
    );
}

#[test]
fn test_paragraph_alignment() {
    assert_json_eq(
        common::parts::paragraph_alignment,
        r###""content":[{"Paragraph":{"inner":[{"Text":"left-aligned"}],"alignment":"Left"}},{"Paragraph":{"inner":[{"Text":"right-aligned"}],"alignment":"Right"}},{"Paragraph":{"inner":[{"Text":"center-aligned"}],"alignment":"Centered"}},{"Paragraph":{"inner":[{"Text":"both-aligned"}],"alignment":"Justified"}}]}"###,
    );
}

#[test]
fn test_unordered_list() {
    assert_json_eq(
        common::parts::unordered_list,
        r###""content":[{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_ordered_list() {
    assert_json_eq(
        common::parts::ordered_list,
        r###""content":[{"List":{"kind":"Ordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_labeled_ordered_list() {
    assert_json_eq(
        common::parts::labeled_ordered_list,
        r###""content":[{"List":{"label":"lst1","kind":"Ordered","inner":[{"Item":{"label":"lst1-itm1","inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"label":"lst1-itm2","inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"Item":{"label":"lst1-itm3","inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_nested_unordered_list() {
    assert_json_eq(
        common::parts::nested_unordered_list,
        r###""content":[{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner two"}],"styles":["Plain"]}}]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_nested_ordered_list() {
    assert_json_eq(
        common::parts::nested_ordered_list,
        r###""content":[{"List":{"kind":"Ordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"List":{"kind":"Ordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner two"}],"styles":["Plain"]}}]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_nested_mixed_lists() {
    assert_json_eq(
        common::parts::nested_mixed_lists,
        r###""content":[{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"one"}],"styles":["Plain"]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"two"}],"styles":["Plain"]}}]}},{"List":{"kind":"Ordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner one"}],"styles":["Plain"]}}]}},{"List":{"kind":"Unordered","inner":[{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner inner one"}],"styles":["Plain"]}}]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"inner two"}],"styles":["Plain"]}}]}}]}},{"Item":{"inner":[{"Span":{"inner":[{"Text":"three"}],"styles":["Plain"]}}]}}]}}]}"###,
    );
}

#[test]
fn test_definition_list() {
    assert_json_eq(
        common::parts::definition_list,
        r###""content":[{"DefinitionList":{"inner":[{"term":"Universe","text":{"inner":[{"Text":"Big, really big"}]}}]}}]}"###,
    );
}

#[test]
fn test_block_quote() {
    assert_json_eq(
        common::parts::block_quote,
        r###""content":[{"Quote":{"content":[{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"a block quote"}],"styles":["Plain"]}}],"alignment":"Left"}}]}}]}"###,
    );
}

#[test]
fn test_nested_block_quotes() {
    assert_json_eq(
        common::parts::nested_block_quotes,
        r###""content":[{"Quote":{"content":[{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"a block quote"}],"styles":["Plain"]}}],"alignment":"Left"}},{"Quote":{"content":[{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"another block quote"}],"styles":["Plain"]}}],"alignment":"Left"}}]}}]}}]}"###,
    );
}

#[test]
fn test_text_styles() {
    assert_json_eq(
        common::parts::text_styles,
        r###""content":[{"Paragraph":{"inner":[{"Text":"Here is some"},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"plain"}],"styles":["Plain"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"bold"}],"styles":["Bold"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"italic"}],"styles":["Italic"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"mono"}],"styles":["Mono"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"code"}],"styles":["Code"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"plain"}],"styles":["Plain"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"strikethrough"}],"styles":["Strikethrough"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"underline"}],"styles":["Underline"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"small caps"}],"styles":["SmallCaps"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"superscript"}],"styles":["Superscript"]}}]}},{"Character":"Space"},{"Span":{"inner":[{"Span":{"inner":[{"Text":"subscript"}],"styles":["Subscript"]}}]}},{"Span":{"inner":[{"Span":{"inner":[{"Text":" text."}],"styles":["Plain"]}}]}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_nested_text_styles() {
    assert_json_eq(
        common::parts::nested_text_styles,
        r###""content":[{"Paragraph":{"inner":[{"Text":"Here is some "},{"Span":{"inner":[{"Text":"bold italic"}],"styles":["Bold","Italic"]}},{"Span":{"inner":[{"Span":{"inner":[{"Text":" text."}],"styles":["Plain"]}}]}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"Text":"Here is some "},{"Span":{"inner":[{"Text":"bold italic plain"}],"styles":["Bold","Italic","Plain"]}},{"Span":{"inner":[{"Span":{"inner":[{"Text":" text."}],"styles":["Plain"]}}]}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"Text":"Here is some "},{"Span":{"inner":[{"Text":"bold plain italic"}],"styles":["Bold","Plain","Italic"]}},{"Span":{"inner":[{"Span":{"inner":[{"Text":" text."}],"styles":["Plain"]}}]}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_hyper_links() {
    assert_json_eq(
        common::parts::hyper_links,
        r###""content":[{"Paragraph":{"inner":[{"HyperLink":{"target":{"External":"https://example.org/"}}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"HyperLink":{"target":{"External":"https://example.org/"},"caption":"example"}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"HyperLink":{"target":{"Internal":"section-2"}}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"HyperLink":{"target":{"Internal":"section-2"},"caption":"example"}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_complex_paragraph() {
    assert_json_eq(
        common::parts::complex_paragraph,
        r###""content":[{"Paragraph":{"inner":[{"Text":"This paragraph has "},{"HyperLink":{"target":{"External":"https://example.org/"},"caption":"a link"}},{"Text":", some math:"},{"Character":"NonBreakSpace"},{"Math":"x=2+2^2"},{"Text":", a line break,"},"LineBreak",{"Text":"an image:"},{"Character":"NonBreakSpace"},{"Image":{"path_or_label":"https://example.org/favicon.png","alt_text":"logo"}},{"Character":"NonBreakSpace"},{"Character":"EmDash"},{"Character":"NonBreakSpace"},{"Text":" all together!"}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_document_with_front_matter() {
    assert_json_eq(
        common::parts::document_with_front_matter,
        r###""content":[{"FrontMatter":"TableOfContents"},{"FrontMatter":"TableOfFigures"},{"FrontMatter":"TableOfTables"},{"FrontMatter":"TableOfEquations"},{"FrontMatter":"TableOfListings"},{"Heading":{"level":"Section","inner":[{"Text":"Section One"}]}},{"Heading":{"level":"Section","inner":[{"Text":"Section Two"}]}}]}"###,
    );
}

#[test]
fn test_image_block() {
    assert_json_eq(
        common::parts::image_block,
        r###""content":[{"ImageBlock":{"image":{"path_or_label":"https://example.org/example.png","alt_text":null}}}]}"###,
    );
}

#[test]
fn test_image_block_with_label_and_caption() {
    assert_json_eq(
        common::parts::image_block_with_label_and_caption,
        r###""content":[{"ImageBlock":{"label":"img:example","image":{"path_or_label":"https://example.org/example.png","alt_text":null},"caption":"An Example Image"}}]}"###,
    );
}

#[test]
fn test_math_block() {
    assert_json_eq(
        common::parts::math_block,
        r###""content":[{"MathBlock":{"math":"x=2+2^2"}}]}"###,
    );
}

#[test]
fn test_math_block_with_label_and_caption() {
    assert_json_eq(
        common::parts::math_block_with_label_and_caption,
        r###""content":[{"MathBlock":{"label":"math:example","math":"x=2+2^2","caption":"Example Math"}}]}"###,
    );
}

#[test]
fn test_document_with_metadata() {
    assert_json_eq(
        common::parts::document_with_metadata,
        r###""metadata":[{"Title":"Test Document"},{"Author":{"name":"Simon"}},{"Author":{"name":"Jane","email":"jane@example.org","organization":"Example Inc"}},{"Copyright":{"year":2020,"organization":"Example Inc","comment":"All rights reserved"}},{"Date":"2020-11-08"},{"Keywords":["one","two"]},{"Revision":"1.0"},{"Status":"draft"},{"Other":{"key":"subject","value":"testing"}}],"content":[{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"Some content."}],"styles":["Plain"]}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_comment_and_thematic_break() {
    assert_json_eq(
        common::parts::comment_and_thematic_break,
        r###""content":[{"Comment":"a comment"},{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"before"}],"styles":["Plain"]}}],"alignment":"Left"}},"ThematicBreak",{"Paragraph":{"inner":[{"Span":{"inner":[{"Text":"after"}],"styles":["Plain"]}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_code_blocks() {
    assert_json_eq(
        common::parts::code_blocks,
        r###""content":[{"CodeBlock":{"code":"let x = 1;"}},{"CodeBlock":{"code":"fn main() {}","language":"rust"}},{"CodeBlock":{"label":"lst:query","code":"SELECT * FROM t;","language":"sql","caption":"A query"}},{"Formatted":{"inner":"  pre\n    formatted"}}]}"###,
    );
}

#[test]
fn test_simple_table() {
    assert_json_eq(
        common::parts::simple_table,
        r###""content":[{"Table":{"columns":[{"text":"One","alignment":"Left"},{"text":"Two","alignment":"Left"}],"rows":[{"cells":[{"inner":[{"Span":{"inner":[{"Text":"1"}],"styles":["Plain"]}}]},{"inner":[{"Span":{"inner":[{"Text":"2"}],"styles":["Plain"]}}]}]},{"cells":[{"inner":[{"Span":{"inner":[{"Text":"3"}],"styles":["Plain"]}}]},{"inner":[{"Span":{"inner":[{"Text":"4"}],"styles":["Bold"]}}]}]}]}}]}"###,
    );
}

#[test]
fn test_table_with_alignment_and_caption() {
    assert_json_eq(
        common::parts::table_with_alignment_and_caption,
        r###""content":[{"Table":{"label":"tbl:example","columns":[{"text":"Left","alignment":"Left"},{"text":"Right","alignment":"Right"},{"text":"Centered","alignment":"Centered"},{"text":"Justified","alignment":"Justified"}],"rows":[{"cells":[{"inner":[{"Span":{"inner":[{"Text":"a"}],"styles":["Plain"]}}]},{"inner":[{"Span":{"inner":[{"Text":"b"}],"styles":["Plain"]}}]},{"inner":[{"Span":{"inner":[{"Text":"c"}],"styles":["Plain"]}}]},{"inner":[{"Span":{"inner":[{"Text":"d"}],"styles":["Plain"]}}]}]}],"caption":"An Example Table"}}]}"###,
    );
}

#[test]
fn test_table_with_empty_cells() {
    assert_json_eq(
        common::parts::table_with_empty_cells,
        r###""content":[{"Table":{"columns":[{"text":"One","alignment":"Left"},{"text":"Two","alignment":"Left"}],"rows":[{"cells":[{"inner":[{"Span":{"inner":[{"Text":"1"}],"styles":["Plain"]}}]},{"inner":[{"Character":"NonBreakSpace"}]}]},{"cells":[{"inner":[]},{"inner":[{"Span":{"inner":[{"Text":"4"}],"styles":["Plain"]}}]}]}]}}]}"###,
    );
}

#[test]
fn test_inline_images() {
    assert_json_eq(
        common::parts::inline_images,
        r###""content":[{"Paragraph":{"inner":[{"Image":{"path_or_label":"https://example.org/a.png","alt_text":null}}],"alignment":"Left"}},{"Paragraph":{"inner":[{"Image":{"path_or_label":"https://example.org/b.png","alt_text":"alt text"}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_inline_math() {
    assert_json_eq(
        common::parts::inline_math,
        r###""content":[{"Paragraph":{"inner":[{"Text":"Inline "},{"Math":"e=mc^2"},{"Text":" math."}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_characters() {
    assert_json_eq(
        common::parts::characters,
        r###""content":[{"Paragraph":{"inner":[{"Text":"a"},{"Character":"Space"},{"Text":"b"},{"Character":"NonBreakSpace"},{"Text":"c"},{"Character":"Hyphen"},{"Text":"d"},{"Character":"EnDash"},{"Text":"e"},{"Character":"EmDash"},{"Text":"f"},{"Character":{"Emoji":":smile:"}},{"Character":{"Other":"§"}}],"alignment":"Left"}}]}"###,
    );
}

#[test]
fn test_labeled_paragraph() {
    assert_json_eq(
        common::parts::labeled_paragraph,
        r###""content":[{"Paragraph":{"label":"para-1","inner":[{"Span":{"inner":[{"Text":"A labeled paragraph."}],"styles":["Plain"]}}],"alignment":"Left"}}]}"###,
    );
}
