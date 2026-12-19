use somedoc::model::block::{CodeBlock, HasBlockContent, HasLabel};
use somedoc::model::Document;
use somedoc::write::markdown::MarkdownFlavor;

pub mod common;

#[inline]
fn assert_markdown_eq(part_fn: impl Fn() -> Document, expected: &str) {
    common::assert_serialized_eq(&part_fn(), MarkdownFlavor::PhpExtra.into(), expected)
}

#[test]
fn test_skos() {
    assert_markdown_eq(
        common::skos::document,
        r###"[_metadata_:title]:- "Scheme: Clothing shapes, patterns, and details"
[_metadata_:author]:- "Simon"


# Scheme: Clothing shapes, patterns, and details

[//]: # "TODO:"
[//]: # "- more nested lists"
[//]: # "- tables"


*Terms commonly used to describe fashion items. It includes terms for outline, fit, elements, detailing, and patterns.*

[](http://amazon.com/vocabulary/fashion-design#DesignScheme)

## Labels {#Labels}


> **skos:prefLabel**
> 
> **skos:altLabel**
> 

|Label text|Language|
|:----|:----|
|Clothing shapes, patterns, and details|**en**|


## Other Properties {#Other_Properties}

-----

Jump to: [Concepts Hierarchy](#Concepts_Hierarchy) | [Concepts](#Concepts) | [Collections](#Collections) | [Appendix - RDF](#Appendix_-_RDF)

-----

## Concept Hierarchy {#Concept_Hierarchy}

* **First item**
* Second item
  * *Third item*
* First item


## Appendix - RDF {#Appendix_-_RDF}

``` .turtle
@prefix foo: <...>
foo:bar foo:baz 12.
```

    @prefix foo: <...>
    foo:bar foo:baz 12.
"###,
    );
}

#[test]
fn test_empty_document() {
    assert_markdown_eq(common::parts::empty_document, r###""###);
}

#[test]
fn test_document_with_title() {
    assert_markdown_eq(
        common::parts::document_with_title,
        r###"[_metadata_:title]:- "Test Document"

"###,
    );
}

#[test]
fn test_document_with_heading() {
    assert_markdown_eq(
        common::parts::document_with_heading,
        r###"
# Test Document
"###,
    );
}

#[test]
fn test_document_with_labeled_heading() {
    assert_markdown_eq(
        common::parts::document_with_labeled_heading,
        r###"
# Test Document {#Test_Document}
"###,
    );
}

#[test]
fn test_document_with_headings() {
    assert_markdown_eq(
        common::parts::document_with_headings,
        r###"
# Section

## Sub-section

### Sub-sub-section

#### Sub-sub-sub-section

##### Sub-sub-sub-sub-section

###### Sub-sub-sub-sub-sub-section

####### Sub-sub-sub-sub-sub-sub-section
"###,
    );
}

#[test]
fn test_document_with_front_matter() {
    assert_markdown_eq(
        common::parts::document_with_front_matter,
        r###"










# Section One

# Section Two
"###,
    );
}

#[test]
fn test_paragraph_alignment() {
    assert_markdown_eq(
        common::parts::paragraph_alignment,
        r###"
left-aligned

right-aligned

center-aligned

both-aligned
"###,
    );
}

#[test]
fn test_ordered_list() {
    assert_markdown_eq(
        common::parts::ordered_list,
        r###"
1. one
1. two
1. three

"###,
    );
}

#[test]
fn test_labeled_ordered_list() {
    assert_markdown_eq(
        common::parts::labeled_ordered_list,
        r###"
1. one
1. two
1. three

"###,
    );
}

#[test]
fn test_unordered_list() {
    assert_markdown_eq(
        common::parts::unordered_list,
        r###"
* one
* two
* three

"###,
    );
}

#[test]
fn test_nested_ordered_list() {
    assert_markdown_eq(
        common::parts::nested_ordered_list,
        r###"
1. one
1. two
   1. inner one
   1. inner two
1. three

"###,
    );
}

#[test]
fn test_nested_unordered_list() {
    assert_markdown_eq(
        common::parts::nested_unordered_list,
        r###"
* one
* two
  * inner one
  * inner two
* three

"###,
    );
}

#[test]
fn test_nested_mixed_lists() {
    assert_markdown_eq(
        common::parts::nested_mixed_lists,
        r###"
* one
* two
  1. inner one
     * inner inner one
  1. inner two
* three

"###,
    );
}

#[test]
fn test_definition_list() {
    assert_markdown_eq(
        common::parts::definition_list,
        r###"
Universe
: Big, really big
"###,
    );
}

#[test]
fn test_image_block() {
    assert_markdown_eq(
        common::parts::image_block,
        r###"

![](https://example.org/example.png)
"###,
    );
}

#[test]
fn test_image_block_with_label_and_caption() {
    assert_markdown_eq(
        common::parts::image_block_with_label_and_caption,
        r###"

![](https://example.org/example.png) {#img:example}
"###,
    );
}

#[test]
fn test_math_block() {
    assert_markdown_eq(
        common::parts::math_block,
        r###"

"###,
    );
}

#[test]
fn test_math_block_with_label_and_caption() {
    assert_markdown_eq(
        common::parts::math_block_with_label_and_caption,
        r###"

"###,
    );
}

#[test]
fn test_block_quote() {
    assert_markdown_eq(
        common::parts::block_quote,
        r###"

> a block quote
> 
"###,
    );
}

#[test]
fn test_nested_block_quotes() {
    assert_markdown_eq(
        common::parts::nested_block_quotes,
        r###"

> a block quote
> 
> 
> > another block quote
> > 
> 
"###,
    );
}

#[test]
fn test_text_styles() {
    assert_markdown_eq(
        common::parts::text_styles,
        r###"
Here is some plain **bold** *italic* `mono` `code` plain strikethrough underline small caps superscript subscript text.
"###,
    );
}

#[test]
fn test_nested_text_styles() {
    assert_markdown_eq(
        common::parts::nested_text_styles,
        r###"
Here is some ***bold italic*** text.

Here is some bold italic plain text.

Here is some *bold plain italic* text.
"###,
    );
}

#[test]
fn test_hyper_links() {
    assert_markdown_eq(
        common::parts::hyper_links,
        r###"
[](https://example.org/)

[example](https://example.org/)

[](#section-2)

[example](#section-2)
"###,
    );
}

#[test]
fn test_complex_paragraph() {
    assert_markdown_eq(
        common::parts::complex_paragraph,
        r###"
This paragraph has [a link](https://example.org/), some math:&nbsp;, a line break,  
an image:&nbsp;![logo](https://example.org/favicon.png)&nbsp;---&nbsp; all together!
"###,
    );
}

#[test]
fn test_document_with_metadata() {
    assert_markdown_eq(
        common::parts::document_with_metadata,
        r###"[_metadata_:title]:- "Test Document"
[_metadata_:author]:- "Simon"
[_metadata_:author]:- "Jane(jane@example.org) - Example Inc"
[_metadata_:copyright]:- "2020 Example Inc. - All rights reserved."
[_metadata_:date]:- "2020-11-08"
[_metadata_:keywords]:- "[one, two]"
[_metadata_:revision]:- "1.0"
[_metadata_:status]:- "draft"
[_metadata_:subject]:- "testing"


Some content.
"###,
    );
}

#[test]
fn test_comment_and_thematic_break() {
    assert_markdown_eq(
        common::parts::comment_and_thematic_break,
        r###"
[//]: # "a comment"


before

-----

after
"###,
    );
}

#[test]
fn test_code_blocks() {
    assert_markdown_eq(
        common::parts::code_blocks,
        r###"
```
let x = 1;
```

``` .rust
fn main() {}
```

``` {#lst:query .sql}
SELECT * FROM t;
```

      pre
        formatted
"###,
    );
    assert_markdown_eq(
        || {
            Document::default()
                .add_code_block(
                    CodeBlock::from("plain code")
                        .set_label("lst:plain".parse().unwrap())
                        .clone(),
                )
                .clone()
        },
        r###"
``` {#lst:plain}
plain code
```
"###,
    );
}

#[test]
fn test_simple_table() {
    assert_markdown_eq(
        common::parts::simple_table,
        r###"
|One|Two|
|:----|:----|
|1|2|
|3|**4**|

"###,
    );
}

#[test]
fn test_table_with_alignment_and_caption() {
    assert_markdown_eq(
        common::parts::table_with_alignment_and_caption,
        r###"
|Left|Right|Centered|Justified|
|:----|----:|:---:|-----|
|a|b|c|d|

"###,
    );
}

#[test]
fn test_table_with_empty_cells() {
    assert_markdown_eq(
        common::parts::table_with_empty_cells,
        r###"
|One|Two|
|:----|:----|
|1|&nbsp;|
||4|

"###,
    );
}

#[test]
fn test_inline_images() {
    assert_markdown_eq(
        common::parts::inline_images,
        r###"
![](https://example.org/a.png)

![alt text](https://example.org/b.png)
"###,
    );
}

#[test]
fn test_inline_math() {
    assert_markdown_eq(
        common::parts::inline_math,
        r###"
Inline  math.
"###,
    );
}

#[test]
fn test_characters() {
    assert_markdown_eq(
        common::parts::characters,
        r###"
a b&nbsp;c-d--e---f:smile:§
"###,
    );
}

#[test]
fn test_labeled_paragraph() {
    assert_markdown_eq(
        common::parts::labeled_paragraph,
        r###"
A labeled paragraph.
"###,
    );
}
