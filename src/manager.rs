//! `I18n` facade: catalog directory + locale fallback + lookup.

use crate::locale::Locale;
use crate::plural::{gettext_slot, plural_form};
use crate::po::{Catalog, PoError};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Internationalization service backed by a directory of `.po` catalogs.
pub struct I18n {
    dir: PathBuf,
    /// locale tag -> catalog, loaded lazily.
    catalogs: HashMap<String, Catalog>,
}

/// Result of a translation lookup.
#[derive(Debug, Clone, Serialize)]
pub struct Translation {
    /// Resolved text.
    pub text: String,
    /// Locale actually used (after fallback).
    pub locale_used: String,
    /// Whether the source msgid was found in any catalog.
    pub found: bool,
    /// Plural form selected, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plural_form: Option<String>,
}

impl I18n {
    /// Create a service over a catalog directory (may not exist yet).
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            catalogs: HashMap::new(),
        }
    }

    /// Catalog directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Load (or fetch cached) catalog for a locale tag.
    fn catalog_for(&mut self, tag: &str) -> Result<Option<&Catalog>, PoError> {
        let normalized = tag.replace('_', "-");
        if !self.catalogs.contains_key(&normalized) {
            let path = self.dir.join(format!("{normalized}.po"));
            let cat = if path.exists() {
                Some(Catalog::load(&path)?)
            } else {
                // try lowercase filename variant
                let lower = self.dir.join(format!("{}.po", normalized.to_lowercase()));
                if lower.exists() {
                    Some(Catalog::load(&lower)?)
                } else {
                    None
                }
            };
            self.catalogs
                .insert(normalized.clone(), cat.unwrap_or_default());
        }
        Ok(self.catalogs.get(&normalized).filter(|c| !c.is_empty()))
    }

    /// Available locale tags (from `.po` file stems).
    pub fn available_locales(&mut self) -> Result<Vec<String>, PoError> {
        let mut out: Vec<String> = self.catalogs.keys().cloned().collect();
        if self.dir.exists() {
            for e in std::fs::read_dir(&self.dir)? {
                let e = e?;
                let p = e.path();
                if p.extension().and_then(|s| s.to_str()) == Some("po") {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        let tag = stem.replace('_', "-");
                        if !out.contains(&tag) {
                            out.push(tag);
                        }
                    }
                }
            }
        }
        out.sort();
        Ok(out)
    }

    /// Translate `key` for `locale`, walking the fallback chain
    /// (e.g. `fr-CA` -> `fr` -> `en`). Returns the msgid when untranslated.
    pub fn tr(&mut self, locale: &Locale, key: &str) -> Result<Translation, PoError> {
        self.tr_ctx(locale, None, key, None)
    }

    /// Translate with context.
    pub fn tr_ctx(
        &mut self,
        locale: &Locale,
        context: Option<&str>,
        key: &str,
        n: Option<i64>,
    ) -> Result<Translation, PoError> {
        for candidate in locale.fallback_chain() {
            let tag = candidate.to_string();
            if let Some(cat) = self.catalog_for(&tag)? {
                if let Some(t) = cat.lookup(context, key) {
                    if let Some(n) = n {
                        if t.is_plural() {
                            let form = plural_form(&candidate.language, n);
                            let slot = gettext_slot(&candidate.language, form);
                            return Ok(Translation {
                                text: t.plural_at(slot).to_string(),
                                locale_used: tag,
                                found: true,
                                plural_form: Some(form.as_str().to_string()),
                            });
                        }
                    }
                    return Ok(Translation {
                        text: t.singular.clone(),
                        locale_used: tag,
                        found: true,
                        plural_form: None,
                    });
                }
            }
        }
        Ok(Translation {
            text: key.to_string(),
            locale_used: locale.to_string(),
            found: false,
            plural_form: None,
        })
    }

    /// Translate a plural message: picks the form for count `n`.
    pub fn tr_plural(
        &mut self,
        locale: &Locale,
        key: &str,
        n: i64,
    ) -> Result<Translation, PoError> {
        self.tr_ctx(locale, None, key, Some(n))
    }

    /// Interpolate `{name}` placeholders in `text` from `vars`.
    pub fn interpolate(text: &str, vars: &[(String, String)]) -> String {
        let mut out = text.to_string();
        for (k, v) in vars {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        out
    }

    /// Text direction for a locale tag.
    pub fn direction(locale: &Locale) -> &'static str {
        locale.direction().as_str()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locale::Direction;
    use std::io::Write;

    fn fixture_dir() -> (tempfile::TempDir, std::path::PathBuf) {
        let d = tempfile::tempdir().unwrap();
        let mut f = std::fs::File::create(d.path().join("fr.po")).unwrap();
        writeln!(
            f,
            "msgid \"hello\"\nmsgstr \"bonjour\"\n\nmsgid \"file\"\nmsgid_plural \"files\"\nmsgstr[0] \"%d fichier\"\nmsgstr[1] \"%d fichiers\"\n"
        )
        .unwrap();
        let mut e = std::fs::File::create(d.path().join("en.po")).unwrap();
        writeln!(e, "msgid \"hello\"\nmsgstr \"hello-en\"\n").unwrap();
        let path = d.path().to_path_buf();
        (d, path)
    }

    #[test]
    fn translates_and_falls_back() {
        let (_t, dir) = fixture_dir();
        let mut i18n = I18n::new(&dir);
        let fr = Locale::parse("fr").unwrap();
        let t = i18n.tr(&fr, "hello").unwrap();
        assert_eq!(t.text, "bonjour");
        assert_eq!(t.locale_used, "fr");
        assert!(t.found);
        // fr-CA falls back to fr
        let frca = Locale::parse("fr-CA").unwrap();
        let t2 = i18n.tr(&frca, "hello").unwrap();
        assert_eq!(t2.text, "bonjour");
        assert_eq!(t2.locale_used, "fr");
        // missing key returns msgid
        let t3 = i18n.tr(&fr, "nonexistent").unwrap();
        assert_eq!(t3.text, "nonexistent");
        assert!(!t3.found);
    }

    #[test]
    fn plural_selection() {
        let (_t, dir) = fixture_dir();
        let mut i18n = I18n::new(&dir);
        let fr = Locale::parse("fr").unwrap();
        let t = i18n.tr_plural(&fr, "file", 1).unwrap();
        assert_eq!(t.text, "%d fichier");
        assert_eq!(t.plural_form.as_deref(), Some("one"));
        let t2 = i18n.tr_plural(&fr, "file", 5).unwrap();
        assert_eq!(t2.text, "%d fichiers");
        assert_eq!(t2.plural_form.as_deref(), Some("other"));
    }

    #[test]
    fn interpolation_and_direction() {
        assert_eq!(
            I18n::interpolate(
                "Hello {name}, you have {n} msgs",
                &[("name".into(), "Al".into()), ("n".into(), "3".into())]
            ),
            "Hello Al, you have 3 msgs"
        );
        assert_eq!(I18n::direction(&Locale::parse("ar").unwrap()), "rtl");
        assert_eq!(Direction::Rtl.as_str(), "rtl");
    }

    #[test]
    fn lists_locales() {
        let (_t, dir) = fixture_dir();
        let mut i18n = I18n::new(&dir);
        let locs = i18n.available_locales().unwrap();
        assert!(locs.contains(&"fr".to_string()));
        assert!(locs.contains(&"en".to_string()));
    }
}
