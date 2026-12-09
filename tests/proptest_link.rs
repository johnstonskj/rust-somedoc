use proptest::prelude::*;
use somedoc::model::block::{Caption, HasCaption, Label};
use somedoc::model::inline::{HyperLink, HyperLinkTarget};
use std::str::FromStr;

// ------------------------------------------------------------------------------------------------
// API Tests
// ------------------------------------------------------------------------------------------------

#[test]
fn test_link_alt_text() {
    let link = HyperLink::external_with_caption_str("https://example.org/", "example");
    assert!(link.is_external());
    assert_eq!(
        link.caption().as_ref().map(|c| c.inner().as_str()),
        Some("example")
    );

    let link = HyperLink::internal_with_caption_str(Label::from_str("sec-1").unwrap(), "section");
    assert!(link.is_internal());
    assert_eq!(
        link.caption().as_ref().map(|c| c.inner().as_str()),
        Some("section")
    );
}

#[test]
fn test_link_alt_content() {
    let mut link = HyperLink::external("https://example.org/");
    assert!(!link.has_caption());
    let _ = link.set_caption(Caption::from("example"));
    assert!(link.has_caption());
    let _ = link.unset_caption();
    assert!(!link.has_caption());
    assert_eq!(
        link.target(),
        &HyperLinkTarget::External("https://example.org/".to_string())
    );
}

// ------------------------------------------------------------------------------------------------
// Automated Property Tests
// ------------------------------------------------------------------------------------------------

proptest! {
    #[test]
    fn doesnt_crash(s in "\\PC*", l in "\\PC*") {
        let _ = HyperLink::external(&s);
        let _ = HyperLink::external_with_caption_str(&s, &l);
    }
}
