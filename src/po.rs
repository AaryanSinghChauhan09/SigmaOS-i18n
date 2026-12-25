//! Gettext `.po` catalog parser.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Message key: optional context + singular id (+ optional plural id).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MsgKey {
    /// `msgctxt` value, if present.
    pub context: Option<String>,
    /// `msgid`.
    pub id: String,
    /// `msgid_plural`, if present.
    pub id_plural: Option<String>,
}

/// A translated message: singular `msgstr` or indexed plural forms.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Translation {
    /// Singular translation (`msgstr`).
    pub singular: String,
    /// Plural forms `msgstr[0..n]` in file order.
    pub plurals: Vec<String>,
    /// `msgid_plural` source string, when present.
    pub id_plural: Option<String>,
}

impl Translation {
    /// True when this entry has plural forms.
    pub fn is_plural(&self) -> bool {
        !self.plurals.is_empty()
    }

    /// Pick a form by gettext slot index, falling back to the last
    /// available form (conventionally `other`).
    pub fn plural_at(&self, slot: usize) -> &str {
        if self.plurals.is_empty() {
            return &self.singular;
        }
        self.plurals
            .get(slot)
            .or_else(|| self.plurals.last())
            .map(String::as_str)
            .unwrap_or(&self.singular)
    }
}

/// A parsed `.po` file.
#[derive(Debug, Default)]
pub struct Catalog {
    entries: HashMap<MsgKey, Translation>,
}

impl Catalog {
    /// Empty catalog.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Look up a message.
    pub fn get(&self, key: &MsgKey) -> Option<&Translation> {
        self.entries.get(key)
    }

    /// Look up by raw parts.
    pub fn lookup(&self, context: Option<&str>, id: &str) -> Option<&Translation> {
        self.get(&MsgKey {
            context: context.map(String::from),
            id: id.to_string(),
            id_plural: None,
        })
        .or_else(|| {
            // Fall back to context-less entry.
            if context.is_some() {
                self.get(&MsgKey {
                    context: None,
                    id: id.to_string(),
                    id_plural: None,
                })
            } else {
                None
            }
        })
    }

    /// Insert/replace an entry (used by tests and tools).
    pub fn insert(&mut self, key: MsgKey, value: Translation) {
        self.entries.insert(key, value);
    }

    /// Parse a `.po` file from a string.
    pub fn parse(text: &str) -> Result<Self, PoError> {
        let mut cat = Catalog::new();
        let mut ctx: Option<String> = None;
        let mut id: Option<String> = None;
        let mut id_plural: Option<String> = None;
        let mut singular: Option<String> = None;
        let mut plurals: Vec<(usize, String)> = Vec::new();
        let mut obsolete = false;

        let flush = |cat: &mut Catalog,
                     ctx: &mut Option<String>,
                     id: &mut Option<String>,
                     idp: &mut Option<String>,
                     sing: &mut Option<String>,
                     plur: &mut Vec<(usize, String)>| {
            if let Some(i) = id.take() {
                if i.is_empty() {
                    // header entry — skip
                    *ctx = None;
                    *idp = None;
                    *sing = None;
                    plur.clear();
                    return;
                }
                let had_plural = !plur.is_empty();
                let mut p: Vec<String> = vec![String::new(); 8];
                let mut max = 0usize;
                for (idx, s) in plur.drain(..) {
                    if idx < 8 {
                        p[idx] = s;
                    }
                    max = max.max(idx);
                }
                let plural_vec: Vec<String> = if had_plural {
                    p.truncate(max + 1);
                    p
                } else {
                    Vec::new()
                };
                cat.entries.insert(
                    MsgKey {
                        context: ctx.take(),
                        id: i,
                        id_plural: None,
                    },
                    Translation {
                        singular: sing.take().unwrap_or_default(),
                        plurals: plural_vec,
                        id_plural: idp.take(),
                    },
                );
            } else {
                *ctx = None;
                *idp = None;
                *sing = None;
                plur.clear();
            }
        };

        for raw in text.lines() {
            let line = raw.trim_end();
            let t = line.trim();
            if t.is_empty() || t.starts_with('#') {
                if t.starts_with("#~") {
                    obsolete = true;
                } else if t.is_empty() {
                    // blank line separates entries
                    flush(
                        &mut cat,
                        &mut ctx,
                        &mut id,
                        &mut id_plural,
                        &mut singular,
                        &mut plurals,
                    );
                    obsolete = false;
                }
                continue;
            }
            if obsolete {
                continue;
            }
            if let Some(rest) = t.strip_prefix("msgctxt ") {
                ctx = Some(unquote(rest)?);
            } else if let Some(rest) = t.strip_prefix("msgid_plural ") {
                id_plural = Some(unquote(rest)?);
            } else if let Some(rest) = t.strip_prefix("msgid ") {
                id = Some(unquote(rest)?);
            } else if let Some(rest) = t.strip_prefix("msgstr[") {
                let close = rest.find(']').ok_or(PoError::BadLine(line.into()))?;
                let idx: usize = rest[..close]
                    .trim()
                    .parse()
                    .map_err(|_| PoError::BadLine(line.into()))?;
                plurals.push((idx, unquote(rest[close + 1..].trim_start())?));
            } else if let Some(rest) = t.strip_prefix("msgstr ") {
                singular = Some(unquote(rest)?);
            }
            // other directives (msgfmt, fuzzy flags via comments) ignored
        }
        flush(
            &mut cat,
            &mut ctx,
            &mut id,
            &mut id_plural,
            &mut singular,
            &mut plurals,
        );
        Ok(cat)
    }

    /// Load a `.po` file from disk.
    pub fn load(path: &Path) -> Result<Self, PoError> {
        let text = fs::read_to_string(path)?;
        Catalog::parse(&text)
    }

    /// Load all `*.po` files in `dir` keyed by locale tag derived from
    /// file stem (e.g. `fr.po`, `pt_BR.po`).
    pub fn load_dir(dir: &Path) -> Result<HashMap<String, Catalog>, PoError> {
        let mut out = HashMap::new();
        for e in fs::read_dir(dir)? {
            let e = e?;
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) == Some("po") {
                let stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                out.insert(stem, Catalog::load(&p)?);
            }
        }
        Ok(out)
    }
}

/// Errors from `.po` parsing/loading.
#[derive(Debug, thiserror::Error)]
pub enum PoError {
    /// I/O failure.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// Malformed line.
    #[error("bad .po line: {0}")]
    BadLine(String),
    /// Unterminated or invalid quoted string.
    #[error("bad string literal: {0}")]
    BadString(String),
}

/// Unquote a gettext string literal, handling `\n`, `\t`, `\"`, `\\`.
fn unquote(s: &str) -> Result<String, PoError> {
    let s = s.trim();
    if !s.starts_with('"') {
        return Err(PoError::BadString(s.into()));
    }
    let mut out = String::new();
    let mut chars = s[1..].chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Ok(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => return Err(PoError::BadString(s.into())),
            },
            other => out.push(other),
        }
    }
    Err(PoError::BadString(s.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
msgid ""
msgstr "Content-Type: text/plain; charset=UTF-8\n"

msgid "hello"
msgstr "bonjour"

msgctxt "menu"
msgid "open"
msgstr "ouvrir"

msgid "file"
msgid_plural "files"
msgstr[0] "un fichier"
msgstr[1] "%d fichiers"

#~ msgid "obsolete"
#~ msgstr "ignore"
"#;

    #[test]
    fn parses_basic_entries() {
        let cat = Catalog::parse(SAMPLE).unwrap();
        assert_eq!(cat.len(), 3);
        let t = cat.lookup(None, "hello").unwrap();
        assert_eq!(t.singular, "bonjour");
    }

    #[test]
    fn context_and_plural() {
        let cat = Catalog::parse(SAMPLE).unwrap();
        let t = cat.lookup(Some("menu"), "open").unwrap();
        assert_eq!(t.singular, "ouvrir");
        let p = cat.lookup(None, "file").unwrap();
        assert!(p.is_plural());
        assert_eq!(p.plural_at(0), "un fichier");
        assert_eq!(p.plural_at(1), "%d fichiers");
        assert_eq!(p.plural_at(9), "%d fichiers"); // fallback to last
    }

    #[test]
    fn obsolete_and_header_skipped() {
        let cat = Catalog::parse(SAMPLE).unwrap();
        assert!(cat.lookup(None, "obsolete").is_none());
        assert!(cat.lookup(None, "").is_none());
    }

    #[test]
    fn escapes_decoded() {
        let cat = Catalog::parse("msgid \"a\\nb\\t\\\"c\\\\\"\nmsgstr \"x\"\n").unwrap();
        let t = cat.lookup(None, "a\nb\t\"c\\").unwrap();
        assert_eq!(t.singular, "x");
    }
}
