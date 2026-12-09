/*!
This module introduces the ability to read the JSON representation used for external tool
integration.

# Example

```rust
use somedoc::model::block::HasBlockContent;
use somedoc::model::{Document, HasInnerContent};
use somedoc::read::from_str;
use somedoc::write::{write_document_to_string, OutputFormat};

let mut document = Document::default();
let _ = document.set_title("Example").add_thematic_break();

let json = write_document_to_string(&document, OutputFormat::Json).unwrap();
let document = from_str(&json).unwrap();

assert!(document.has_metadata());
assert_eq!(document.inner().len(), 1);
```

*/

use crate::model::Document;
use std::io::Read;

/// Parse a `Document` instance from the JSON provided in the `json` string.
pub fn from_str(json: &str) -> crate::error::Result<Document> {
    let doc: Document = serde_json::from_str(json)?;
    Ok(doc)
}

/// Read from the provided `reader` and parse the JSON into a `Document` instance.
pub fn from_reader(reader: impl Read) -> crate::error::Result<Document> {
    let doc: Document = serde_json::from_reader(reader)?;
    Ok(doc)
}
