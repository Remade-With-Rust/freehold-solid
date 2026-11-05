//! XML reading for the importers (SVG, 3MF, URDF checks) and the 3D-mouse settings, on
//! [rusty_xml](https://github.com/Remade-With-Rust/rusty_xml) (libxml2 remade in Rust, no C).
//!
//! [`events`] parses a document and walks it into the events the readers match on: an element
//! with children is a [`XmlEvent::Start`] … [`XmlEvent::End`] pair, one without is a single
//! [`XmlEvent::Empty`]; text and CDATA come trimmed, whitespace-only text not at all. Names are
//! local names (no prefix); attribute values are entity-decoded and normalised by the parser.

use rusty_xml::{NodeId, NodeKind, XmlDoc};

/// An element: its local name and its attributes, in document order, by local name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Local name.
    pub name: String,
    /// `(local name, value)`.
    pub attrs: Vec<(String, String)>,
}

impl Element {
    /// The value of the attribute `name` (local name).
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

/// One step through a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlEvent {
    /// An element with children; its [`XmlEvent::End`] follows them.
    Start(Element),
    /// An element without children.
    Empty(Element),
    /// The end of a [`XmlEvent::Start`] element: its local name.
    End(String),
    /// Text or CDATA, trimmed (never empty).
    Text(String),
}

/// Most elements, texts and attributes a document may hold.
const MAX_EVENTS: usize = 50_000_000;

/// The events of `xml`, in document order. Network access and external entities are off.
pub fn events(xml: &[u8]) -> Result<Vec<XmlEvent>, String> {
    let doc = rusty_xml::xml_read_memory(xml, None, None, rusty_xml::XML_PARSE_NONET).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    // Iterative walk: (node, entered). Deep documents can't overflow the stack.
    let mut stack: Vec<(NodeId, bool)> = Vec::new();
    let mut child = doc.first_child(NodeId::DOCUMENT);
    while let Some(id) = child {
        stack.push((id, false));
        child = doc.next_sibling(id);
    }
    stack.reverse();
    while let Some((id, entered)) = stack.pop() {
        if out.len() > MAX_EVENTS {
            return Err("the XML document is too large".into());
        }
        match doc.kind(id) {
            NodeKind::Element if entered => out.push(XmlEvent::End(doc.name(id).to_string())),
            NodeKind::Element => {
                let el = element(&doc, id);
                let Some(first) = doc.first_child(id) else {
                    out.push(XmlEvent::Empty(el));
                    continue;
                };
                out.push(XmlEvent::Start(el));
                stack.push((id, true));
                let mut kids = Vec::new();
                let mut c = Some(first);
                while let Some(k) = c {
                    kids.push((k, false));
                    c = doc.next_sibling(k);
                }
                stack.extend(kids.into_iter().rev());
            }
            NodeKind::Text | NodeKind::CData => {
                let t = doc.content(id).trim();
                if !t.is_empty() {
                    out.push(XmlEvent::Text(t.to_string()));
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

fn element(doc: &XmlDoc, id: NodeId) -> Element {
    let mut attrs = Vec::new();
    let mut a = doc.first_attr(id);
    while let Some(at) = a {
        let name = doc.name(at).to_string();
        let value = doc.xml_get_prop(id, &name).unwrap_or_else(|| doc.content(at).to_string());
        attrs.push((name, value));
        a = doc.next_sibling(at);
    }
    Element { name: doc.name(id).to_string(), attrs }
}

/// `s` with `&`, `<`, `>`, `"` and `'` escaped, for an attribute value or text.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn el(name: &str, attrs: &[(&str, &str)]) -> Element {
        Element { name: name.into(), attrs: attrs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }

    #[test]
    fn elements_text_and_attributes_in_document_order() {
        let xml = br#"<?xml version="1.0"?>
<svg xmlns="http://www.w3.org/2000/svg" xmlns:x="urn:x" width="10" x:id="a &amp; b">
  <g transform="translate(1 2)"><rect x="1" y="2"/></g>
  <text>  Hi &lt;there&gt;  </text>
  <![CDATA[raw <cdata>]]>
</svg>"#;
        let ev = events(xml).unwrap();
        assert_eq!(
            ev,
            vec![
                XmlEvent::Start(el("svg", &[("width", "10"), ("id", "a & b")])),
                XmlEvent::Start(el("g", &[("transform", "translate(1 2)")])),
                XmlEvent::Empty(el("rect", &[("x", "1"), ("y", "2")])),
                XmlEvent::End("g".into()),
                XmlEvent::Start(el("text", &[])),
                XmlEvent::Text("Hi <there>".into()),
                XmlEvent::End("text".into()),
                XmlEvent::Text("raw <cdata>".into()),
                XmlEvent::End("svg".into()),
            ]
        );
    }

    #[test]
    fn malformed_xml_is_an_error_not_a_panic() {
        assert!(events(b"<a><b></a>").is_err());
        assert!(events(b"").is_err());
    }

    #[test]
    fn escape_round_trips_through_the_parser() {
        let s = r#"a<b>&"c'"#;
        let xml = format!(r#"<r v="{}"/>"#, escape(s));
        assert_eq!(events(xml.as_bytes()).unwrap(), vec![XmlEvent::Empty(el("r", &[("v", s)]))]);
    }
}
