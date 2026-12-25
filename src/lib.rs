//! SigmaOS-i18n — internationalization framework.
//!
//! Gettext `.po` catalog parsing, locale fallback chains, CLDR-lite
//! plural rules, RTL detection, and `{var}` interpolation — the i18n
//! layer that sits above per-locale translation catalogs.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod locale;
pub mod manager;
pub mod plural;
pub mod po;

pub use locale::{Direction, Locale};
pub use manager::{I18n, Translation};
pub use plural::{gettext_slot, plural_form, PluralForm};
pub use po::{Catalog, MsgKey, PoError, Translation as PoTranslation};

/// Errors raised by this component.
#[derive(Debug, thiserror::Error)]
pub enum I18nError {
    /// `.po` parse or load failure.
    #[error("catalog error: {0}")]
    Catalog(#[from] PoError),
    /// Invalid locale tag.
    #[error("invalid locale: {0}")]
    Locale(String),
}

/// Result alias.
pub type I18nResult<T> = Result<T, I18nError>;
