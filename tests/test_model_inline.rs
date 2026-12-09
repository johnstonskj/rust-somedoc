use somedoc::model::block::{AutoLabel, BlockContent, HasLabel, Heading, Label, Paragraph};
use somedoc::model::inline::text::Size;
use somedoc::model::inline::{
    Character, Emoji, HasInlineContent, HyperLink, HyperLinkTarget, Image, InlineContent, Math,
    Span, SpanStyle, Text,
};
use somedoc::model::{HasInnerContent, HasStyles};
use std::str::FromStr;

fn label(s: &str) -> Label {
    Label::from_str(s).unwrap()
}

// ------------------------------------------------------------------------------------------------
// HasInlineContent constructors and adders
// ------------------------------------------------------------------------------------------------

#[test]
fn test_has_inline_content_constructors() {
    fn first(para: Paragraph) -> InlineContent {
        para.into_inner().remove(0)
    }
    assert!(matches!(
        first(Paragraph::link(HyperLink::external("x"))),
        InlineContent::HyperLink(_)
    ));
    assert!(matches!(
        first(Paragraph::image(Image::new("x"))),
        InlineContent::Image(_)
    ));
    assert!(matches!(
        first(Paragraph::text(Text::new("x"))),
        InlineContent::Text(_)
    ));
    assert!(matches!(
        first(Paragraph::math(Math::default())),
        InlineContent::Math(_)
    ));
    assert!(matches!(
        first(Paragraph::text_str("x")),
        InlineContent::Text(_)
    ));
    assert!(matches!(
        first(Paragraph::character(Character::Hyphen)),
        InlineContent::Character(Character::Hyphen)
    ));
    assert!(matches!(
        first(Paragraph::line_break()),
        InlineContent::LineBreak
    ));
    assert!(matches!(
        first(Paragraph::span(Span::default())),
        InlineContent::Span(_)
    ));
}

#[test]
fn test_has_inline_content_adders() {
    let para = Paragraph::default()
        .add_link(HyperLink::external("x"))
        .add_image(Image::new("x"))
        .add_text(Text::new("x"))
        .add_text_str("x")
        .add_math(Math::default())
        .add_character(Character::Hyphen)
        .add_space()
        .add_non_breaking_space()
        .add_line_break()
        .add_span(Span::default())
        .clone();
    let inner = para.inner();
    assert_eq!(inner.len(), 10);
    assert!(matches!(
        inner[6],
        InlineContent::Character(Character::Space)
    ));
    assert!(matches!(
        inner[7],
        InlineContent::Character(Character::NonBreakSpace)
    ));
}

#[test]
fn test_has_inline_content_from_impls() {
    assert_eq!(Paragraph::from("a").unformatted_string(), "a");
    assert_eq!(Paragraph::from("a".to_string()).unformatted_string(), "a");
    assert_eq!(
        Paragraph::from(Into::<InlineContent>::into(Text::new("a"))).unformatted_string(),
        "a"
    );
    assert_eq!(
        Paragraph::from(vec![Text::new("a").into(), Text::new("b").into()]).unformatted_string(),
        "ab"
    );
}

// ------------------------------------------------------------------------------------------------
// Span styles
// ------------------------------------------------------------------------------------------------

#[test]
fn test_span_style_constructors() {
    let cases: Vec<(Span, Span, SpanStyle)> = vec![
        (
            Span::plain_str("x"),
            Span::plain(Text::new("x").into()),
            SpanStyle::Plain,
        ),
        (
            Span::italic_str("x"),
            Span::italic(Text::new("x").into()),
            SpanStyle::Italic,
        ),
        (
            Span::bold_str("x"),
            Span::bold(Text::new("x").into()),
            SpanStyle::Bold,
        ),
        (
            Span::mono_str("x"),
            Span::mono(Text::new("x").into()),
            SpanStyle::Mono,
        ),
        (
            Span::code_str("x"),
            Span::code(Text::new("x").into()),
            SpanStyle::Code,
        ),
        (
            Span::strikethrough_str("x"),
            Span::strikethrough(Text::new("x").into()),
            SpanStyle::Strikethrough,
        ),
        (
            Span::underline_str("x"),
            Span::underline(Text::new("x").into()),
            SpanStyle::Underline,
        ),
        (
            Span::small_caps_str("x"),
            Span::small_caps(Text::new("x").into()),
            SpanStyle::SmallCaps,
        ),
        (
            Span::superscript_str("x"),
            Span::superscript(Text::new("x").into()),
            SpanStyle::Superscript,
        ),
        (
            Span::subscript_str("x"),
            Span::subscript(Text::new("x").into()),
            SpanStyle::Subscript,
        ),
    ];
    for (from_str, from_inline, style) in cases {
        for para in vec![from_str, from_inline] {
            let span = match para.into_inner().remove(0) {
                InlineContent::Span(span) => span,
                other => panic!("expected a span, not {:?}", other),
            };
            assert_eq!(span.styles(), &vec![style.clone()]);
            assert_eq!(span.unformatted_string(), "x");
        }
    }
}

#[test]
fn test_span_constructors() {
    assert_eq!(
        Span::with_style("x", SpanStyle::Bold).styles(),
        &vec![SpanStyle::Bold]
    );
    assert_eq!(
        Span::with_styles("x", vec![SpanStyle::Bold, SpanStyle::Italic]).styles(),
        &vec![SpanStyle::Bold, SpanStyle::Italic]
    );
    assert_eq!(
        Span::inner_with_style(InlineContent::LineBreak, SpanStyle::Mono).styles(),
        &vec![SpanStyle::Mono]
    );
    assert_eq!(
        Span::inner_with_styles(
            InlineContent::LineBreak,
            vec![SpanStyle::Sized(Size::Large)]
        )
        .styles(),
        &vec![SpanStyle::Sized(Size::Large)]
    );
    assert!(matches!(
        Span::space().inner()[0],
        InlineContent::Character(Character::Space)
    ));
}

#[test]
fn test_span_has_styles() {
    let mut span = Span::default();
    assert!(!span.has_styles());
    span.add_style(SpanStyle::Bold).unwrap();
    assert!(span.has_styles());
    span.styles_mut().clear();
    assert!(!span.has_styles());
}

#[test]
fn test_style_defaults() {
    assert_eq!(SpanStyle::default(), SpanStyle::Plain);
    assert_eq!(Size::default(), Size::Normal);
}

// ------------------------------------------------------------------------------------------------
// Unformatted strings and auto-labels
// ------------------------------------------------------------------------------------------------

#[test]
fn test_unformatted_string_with_spans() {
    let para = Paragraph::default()
        .add_text_str("Hello")
        .add_space()
        .add_span(Span::bold_str("World"))
        .add_text_str("!")
        .clone();
    assert_eq!(para.unformatted_string(), "Hello World!");
}

#[test]
fn test_unformatted_string_with_nested_spans_and_characters() {
    let para = Paragraph::default()
        .add_span(Span::bold(Span::italic_str("a").into()))
        .add_character(Character::NonBreakSpace)
        .add_character(Character::Hyphen)
        .add_character(Character::EnDash)
        .add_character(Character::EmDash)
        .add_character(Character::Emoji(Emoji::from_str("smile").unwrap()))
        .add_character(Character::Other('z'))
        .add_line_break()
        .add_image(Image::new("ignored.png"))
        .add_link(HyperLink::external("ignored"))
        .add_math(Math::from_str("ignored").unwrap())
        .clone();
    assert_eq!(para.unformatted_string(), "a ------:smile:z\n");
}

#[test]
fn test_auto_label_with_spans() {
    let heading = Heading::section("Hello ")
        .add_span(Span::bold_str("World"))
        .auto_label()
        .clone();
    assert_eq!(heading.label(), &Some(label("Hello_World")));
}

// ------------------------------------------------------------------------------------------------
// Text, Math, Image
// ------------------------------------------------------------------------------------------------

#[test]
fn test_text() {
    assert_eq!(Text::default().inner(), "");
    assert_eq!(Text::new("a").inner(), "a");
    assert_eq!(Text::from("a".to_string()).into_inner(), "a");
    assert_eq!(Text::from("abc").len(), 3);
}

#[test]
fn test_math() {
    assert_eq!(Math::default().inner(), "");
    let math = Math::from_str("x=1").unwrap();
    assert_eq!(math.len(), 3);
    assert_eq!(math.into_inner(), "x=1");
}

#[test]
fn test_image() {
    let mut image = Image::from("a.png");
    assert_eq!(image.inner(), "a.png");
    assert!(!image.has_alt_text());
    image.set_alt_text("alt");
    assert!(image.has_alt_text());
    assert_eq!(image.alt_text(), &Some("alt".to_string()));
    image.unset_alt_text();
    assert!(!image.has_alt_text());
    let image = Image::with_alt_text("b.png", "b");
    assert_eq!(image.alt_text(), &Some("b".to_string()));
    assert_eq!(Image::from("c.png".to_string()).into_inner(), "c.png");
    let content: BlockContent = Image::new("d.png").into();
    assert!(matches!(content, BlockContent::ImageBlock(_)));
}

// ------------------------------------------------------------------------------------------------
// Hyperlinks
// ------------------------------------------------------------------------------------------------

#[test]
fn test_hyperlink_targets() {
    use somedoc::model::block::{Caption, HasCaption};

    let link = HyperLink::external("https://example.org");
    assert!(link.is_external());
    assert!(!link.is_internal());
    assert_eq!(
        link.target(),
        &HyperLinkTarget::External("https://example.org".to_string())
    );
    assert!(!link.has_caption());

    let link = HyperLink::external_with_caption("https://example.org", Caption::from("c"));
    assert_eq!(link.caption().as_ref().unwrap().inner(), "c");

    let link = HyperLink::internal(label("sec-1"));
    assert!(link.is_internal());
    assert!(!link.is_external());
    assert_eq!(link.target(), &HyperLinkTarget::Internal(label("sec-1")));

    let link = HyperLink::internal_with_caption(label("sec-1"), Caption::from("c"));
    assert_eq!(link.caption().as_ref().unwrap().inner(), "c");

    assert!(HyperLink::from(label("sec-1")).is_internal());
    assert!(HyperLink::from(HyperLinkTarget::External("x".to_string())).is_external());
}

// ------------------------------------------------------------------------------------------------
// Characters
// ------------------------------------------------------------------------------------------------

#[test]
fn test_character_from() {
    assert_eq!(Character::from('x'), Character::Other('x'));
    let emoji = Emoji::from_str("smile").unwrap();
    assert_eq!(emoji.to_string(), ":smile:");
    assert_eq!(Character::from(emoji.clone()), Character::Emoji(emoji));
    assert!(matches!(
        Into::<InlineContent>::into(Character::Hyphen),
        InlineContent::Character(Character::Hyphen)
    ));
}
