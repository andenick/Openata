//! The little XML that Live's files need: a tree that keeps its order, read and written.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub kids: Vec<Node>,
    pub text: String,
}

/// Deeper than anything Live writes. Files come from other people, so there is a limit.
const DEPTH: usize = 64;

pub fn el(name: impl Into<String>, kids: Vec<Node>) -> Node {
    Node { name: name.into(), kids, ..Default::default() }
}
/// `<Name Value="..." />`, which is how Live writes nearly everything.
pub fn val(name: impl Into<String>, v: impl ToString) -> Node {
    el(name, vec![]).with("Value", v)
}

impl Node {
    pub fn with(mut self, key: &str, v: impl ToString) -> Self {
        self.set(key, v);
        self
    }
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.0 == key).map(|a| a.1.as_str())
    }
    pub fn set(&mut self, key: &str, v: impl ToString) {
        match self.attrs.iter_mut().find(|a| a.0 == key) {
            Some(a) => a.1 = v.to_string(),
            None => self.attrs.push((key.into(), v.to_string())),
        }
    }
    /// The element at a path such as `Device/Volume/Manual`. `*` stands for any name.
    pub fn at(&self, path: &str) -> Option<&Node> {
        path.split('/').try_fold(self, |n, p| n.kids.iter().find(|k| p == "*" || k.name == p))
    }
    pub fn at_mut(&mut self, path: &str) -> Option<&mut Node> {
        path.split('/').try_fold(self, |n, p| n.kids.iter_mut().find(|k| p == "*" || k.name == p))
    }
    pub fn value(&self, path: &str) -> Option<&str> {
        self.at(path)?.attr("Value")
    }
    /// Changes the value of an element that exists. An element that this Live version does not
    /// know is not invented.
    pub fn put(&mut self, path: &str, v: impl ToString) -> bool {
        self.at_mut(path).map(|n| n.set("Value", v)).is_some()
    }
    pub fn each(&mut self, f: &mut impl FnMut(&mut Node)) {
        f(self);
        self.kids.iter_mut().for_each(|k| k.each(f));
    }

    pub fn write(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        self.write_into(&mut out, 0);
        out
    }
    fn write_into(&self, out: &mut String, depth: usize) {
        let tabs = "\t".repeat(depth);
        out.push_str(&tabs);
        out.push('<');
        out.push_str(&self.name);
        for (k, v) in &self.attrs {
            out.push_str(&format!(" {k}=\"{}\"", escape(v)));
        }
        if self.kids.is_empty() && self.text.is_empty() {
            out.push_str(" />\n");
            return;
        }
        out.push('>');
        if !self.text.is_empty() {
            for line in self.text.lines() {
                out.push_str(&format!("\n{tabs}\t{}", escape(line)));
            }
        }
        out.push('\n');
        self.kids.iter().for_each(|k| k.write_into(out, depth + 1));
        out.push_str(&format!("{tabs}</{}>\n", self.name));
    }

    pub fn read(text: &str) -> Result<Node, String> {
        let mut r = Reader::from_str(text);
        r.config_mut().trim_text(true);
        let mut open: Vec<Node> = vec![];
        let mut root = None;
        loop {
            let done = match r.read_event().map_err(|e| format!("not valid XML: {e}"))? {
                Event::Start(b) => {
                    if open.len() >= DEPTH {
                        return Err("nested too deeply".into());
                    }
                    open.push(start(&b)?);
                    continue;
                }
                Event::Empty(b) => start(&b)?,
                Event::End(_) => open.pop().ok_or("an element ends that never began")?,
                Event::Text(t) => {
                    let t = t.decode().map_err(|e| e.to_string())?;
                    if let Some(n) = open.last_mut() {
                        n.text.push_str(&t);
                    }
                    continue;
                }
                // Live writes neither, and entity definitions are a known way to blow up a reader.
                Event::DocType(_) | Event::CData(_) => return Err("holds something that Live does not write".into()),
                Event::Eof => break,
                _ => continue,
            };
            match open.last_mut() {
                Some(parent) => parent.kids.push(done),
                None if root.is_none() => root = Some(done),
                None => return Err("more than one root".into()),
            }
        }
        if !open.is_empty() {
            return Err("ends in the middle".into());
        }
        root.ok_or("is empty".into())
    }
}

fn start(b: &BytesStart) -> Result<Node, String> {
    let mut n = el(String::from_utf8_lossy(b.name().as_ref()), vec![]);
    for a in b.attributes() {
        let a = a.map_err(|e| format!("not valid XML: {e}"))?;
        let raw = std::str::from_utf8(&a.value).map_err(|e| e.to_string())?;
        let v = quick_xml::escape::unescape(raw).map_err(|e| format!("not valid XML: {e}"))?;
        n.attrs.push((String::from_utf8_lossy(a.key.as_ref()).into(), v.into()));
    }
    Ok(n)
}

fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\n' => o.push_str("&#10;"),
            // Not allowed in XML in any form.
            c if (c as u32) < 32 && c != '\t' => {}
            c => o.push(c),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() {
        let n = el("A", vec![val("Name", "Kicks & \"hats\" <808> ä\nnew line"), el("Empty", vec![]), Node { text: "AB\nCD".into(), ..el("Hex", vec![]) }]);
        let back = Node::read(&n.write()).unwrap();
        assert_eq!(back.value("Name"), n.value("Name"));
        assert_eq!(back.at("Hex").unwrap().text.split_whitespace().collect::<String>(), "ABCD");
        assert_eq!(back.kids.len(), 3);
    }
    #[test]
    fn refuses_nonsense() {
        for t in ["", "<A>", "<A></B>", "<A/><B/>", "<!DOCTYPE a [<!ENTITY x \"y\">]><a/>", "plain", &"<a>".repeat(100)] {
            assert!(Node::read(t).is_err(), "{t}");
        }
    }
    #[test]
    fn paths_and_values() {
        let mut n = el("A", vec![el("B", vec![val("C", 1), val("C", 2)])]);
        assert_eq!(n.value("*/C"), Some("1"));
        assert!(n.put("B/C", 5) && !n.put("B/D", 5));
        assert_eq!(n.value("B/C"), Some("5"));
    }
}
