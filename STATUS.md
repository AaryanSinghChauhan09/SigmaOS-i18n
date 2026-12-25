# SigmaOS-i18n — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-i18n` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Internationalization: translations, locale data, keyboard layouts, RTL support
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 16 tests green; CLI smoke-tested (tr/plural/direction/locales/fallback/--json, fr fallback chain, plural forms, {var} interpolation)
- **Next Milestone**: `.mo` binary catalog compile/decode, Accept-Language negotiation, full CLDR plural import, Unicode bidi algorithm for RTL rendering
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

BCP-47-lite `Locale` (lang/script/region, parse, Display, fallback chain) · direction detection (RTL languages + RTL scripts) · CLDR-lite plural rules (en/fr/de-style one-other, ar zero-two-few-many-other, ru/uk/pl/cs/sk/he, no-plural CJK/SEA) with gettext slot mapping · gettext `.po` parser (msgctxt, msgid_plural/msgstr[n], escapes, obsolete `#~` entries, header skip) · `I18n` facade: per-locale catalog cache, fallback chain lookup, `{var}` interpolation · CLI `sigmaos-i18n` with `--json`.

## 3. Architecture

`locale`/`plural`/`po`/`manager` modules; pure Rust, no unsafe; serde for JSON output.

## 4. Honest limits

Text `.po` catalogs only — no `.mo` binary compile/decode yet. Plural rules cover major languages, not full CLDR. RTL detection is script/language-table based; no bidi reordering algorithm. Keyboard-layout data lives in SigmaOS-xkeyboard-config; this component covers message/locale infrastructure.
