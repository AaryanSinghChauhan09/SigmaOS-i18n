# SigmaOS-i18n

Internationalization: translations, locale data, keyboard layouts, RTL support

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-i18n`
- **Depends on:** `SigmaOS-system`
- **Test evidence:** `16 tests green (locale parse/fallback/direction, plural rules en/fr/ar/ru/pl/he/ja, .po parse escapes/context/plurals/obsolete, catalog fallback+interpolation); CLI e2e verified`
- **Next milestone:** .mo binary compile/decode, Accept-Language negotiation, CLDR plural data import, RTL bidi algorithm

## Modules

- `locale`
- `manager`
- `plural`
- `po`

## Overview

Internationalization framework for SigmaOS — gettext `.po` catalog parsing,
locale fallback chains, CLDR-lite plural rules, RTL detection, and
`{var}` interpolation.

- **Category:** i18n
- **Engine:** internationalization
- **Language:** Rust
- **License:** GPL-3.0-or-later
- **Provides:** `sigmaos-i18n`

## Features

- `Locale` type: `en`, `en-US`, `zh_Hant_TW` parsing, fallback chains
  (`fr-CA` → `fr` → `en`), LTR/RTL direction detection
- Plural rules for major language families (English-style, French 0/1,
  Arabic 6-form, Slavic one/few/many, Hebrew two/many, no-plural CJK/SEA)
  with correct gettext `msgstr[n]` slot mapping
- Gettext `.po` parser: `msgctxt`, `msgid_plural`/`msgstr[n]`, string
  escapes, obsolete `#~` entries, header skipping
- `I18n` service: catalog directory loading, per-locale cache, fallback
  lookup, `{name}` interpolation
- CLI with `--json` output

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

## Usage

```sh
export SIGMAOS_I18N_DIR=./i18n   # dir of <locale>.po files

sigmaos_i18n tr fr "hello" --catalog ./i18n
sigmaos_i18n tr fr-CA "file" --plural 5 --catalog ./i18n
sigmaos_i18n tr fr "welcome {name}" --catalog ./i18n --arg name=Alice
sigmaos_i18n plural ru 5
sigmaos_i18n direction ar
sigmaos_i18n locales --catalog ./i18n
sigmaos_i18n fallback zh-Hant-TW
```

## Library

```rust
use sigmaos_i18n_lib::{I18n, Locale};

let mut i18n = I18n::new("./i18n");
let fr = Locale::parse("fr-CA")?;
let t = i18n.tr_plural(&fr, "file", 5)?;
let text = I18n::interpolate(&t.text, &[("n".into(), "5".into())]);
```

## Honest limits

See STATUS.md — `.po` text catalogs only (no `.mo` yet), plural rules cover
major languages rather than full CLDR, and RTL is direction detection only
(no bidi reordering).

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-i18n)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
