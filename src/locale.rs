//! BCP-47-style locale representation and direction detection.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// A parsed locale tag: `language[-Script][-REGION]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Locale {
    /// ISO 639 language code, lowercase (e.g. `en`, `zh`).
    pub language: String,
    /// ISO 15924 script code, titlecase (e.g. `Latn`, `Arab`). Optional.
    pub script: Option<String>,
    /// ISO 3166 region code, uppercase (e.g. `US`, `EG`). Optional.
    pub region: Option<String>,
}

impl Locale {
    /// Construct from parts.
    pub fn new(
        language: impl Into<String>,
        script: Option<String>,
        region: Option<String>,
    ) -> Self {
        Self {
            language: language.into().to_lowercase(),
            script: script.map(|s| {
                let mut c = s.chars();
                match c.next() {
                    Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
                    None => String::new(),
                }
            }),
            region: region.map(|r| r.to_uppercase()),
        }
    }

    /// Parse a locale tag like `en`, `en-US`, `zh_Hant_TW`, `sr-Latn`.
    pub fn parse(tag: &str) -> Result<Self, String> {
        let tag = tag.trim().replace('_', "-");
        if tag.is_empty() {
            return Err("empty locale tag".into());
        }
        let mut parts = tag.split('-');
        let language = parts.next().unwrap().to_lowercase();
        if language.is_empty() || language.len() > 8 {
            return Err(format!("invalid language subtag '{language}'"));
        }
        let mut script = None;
        let mut region = None;
        for p in parts {
            if p.is_empty() {
                continue;
            }
            if p.len() == 4 && p.chars().all(|c| c.is_ascii_alphabetic()) && script.is_none() {
                script = Some(p.to_string());
            } else if ((p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic()))
                || (p.len() == 3 && p.chars().all(|c| c.is_ascii_digit())))
                && region.is_none()
            {
                region = Some(p.to_string());
            }
            // ignore variants/extensions
        }
        Ok(Self {
            language,
            script,
            region,
        })
    }

    /// Text direction for this locale.
    pub fn direction(&self) -> Direction {
        // RTL languages (script or language based).
        if let Some(s) = &self.script {
            if matches!(
                s.as_str(),
                "Arab" | "Hebr" | "Syrc" | "Thaa" | "Nkoo" | "Adlm" | "Rohg"
            ) {
                return Direction::Rtl;
            }
        }
        if matches!(
            self.language.as_str(),
            "ar" | "he" | "fa" | "ur" | "ps" | "sd" | "ug" | "yi" | "dv" | "ku" | "ckb"
        ) {
            return Direction::Rtl;
        }
        Direction::Ltr
    }

    /// Fallback chain: `zh-Hant-TW` -> `zh-Hant` -> `zh` -> `en` handled by caller.
    /// Returns progressively less specific tags, most specific first.
    pub fn fallback_chain(&self) -> Vec<Locale> {
        let mut chain = vec![self.clone()];
        if self.region.is_some() || self.script.is_some() {
            let mut l = self.clone();
            l.region = None;
            if !chain.contains(&l) {
                chain.push(l);
            }
        }
        if self.script.is_some() {
            let mut l = self.clone();
            l.script = None;
            l.region = None;
            if !chain.contains(&l) {
                chain.push(l);
            }
        }
        if self.language != "en" {
            chain.push(Locale::new("en", None, None));
        }
        chain
    }

    /// Match specificity: `self` matches `other` when other's language equals
    /// and script/region constraints hold (missing parts in `other` are wild).
    pub fn matches(&self, other: &Locale) -> bool {
        self.language == other.language
            && self
                .script
                .as_ref()
                .map_or(true, |s| Some(s) == other.script.as_ref())
            && self
                .region
                .as_ref()
                .map_or(true, |r| Some(r) == other.region.as_ref())
    }
}

impl FromStr for Locale {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Locale::parse(s)
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.language)?;
        if let Some(s) = &self.script {
            write!(f, "-{s}")?;
        }
        if let Some(r) = &self.region {
            write!(f, "-{r}")?;
        }
        Ok(())
    }
}

/// Text direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Left-to-right.
    Ltr,
    /// Right-to-left.
    Rtl,
}

impl Direction {
    /// `"ltr"` or `"rtl"`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Ltr => "ltr",
            Direction::Rtl => "rtl",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_variants() {
        assert_eq!(Locale::parse("en").unwrap().language, "en");
        let l = Locale::parse("zh_Hant_TW").unwrap();
        assert_eq!(l.language, "zh");
        assert_eq!(l.script.as_deref(), Some("Hant"));
        assert_eq!(l.region.as_deref(), Some("TW"));
        assert_eq!(Locale::parse("en-US").unwrap().to_string(), "en-US");
        assert!(Locale::parse("").is_err());
    }

    #[test]
    fn direction_detection() {
        assert_eq!(Locale::parse("en").unwrap().direction(), Direction::Ltr);
        assert_eq!(Locale::parse("ar-EG").unwrap().direction(), Direction::Rtl);
        assert_eq!(Locale::parse("he").unwrap().direction(), Direction::Rtl);
        assert_eq!(
            Locale::parse("en-Arab").unwrap().direction(),
            Direction::Rtl
        );
        assert_eq!(Locale::parse("fa").unwrap().direction(), Direction::Rtl);
    }

    #[test]
    fn fallback_chain_order() {
        let l = Locale::parse("fr-CA").unwrap();
        let chain = l.fallback_chain();
        assert_eq!(chain[0].to_string(), "fr-CA");
        assert_eq!(chain[1].to_string(), "fr");
        assert_eq!(chain[2].to_string(), "en");
        let z = Locale::parse("zh-Hant-TW").unwrap();
        let c = z.fallback_chain();
        assert_eq!(c.len(), 4);
    }
}
