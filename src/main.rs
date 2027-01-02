#![forbid(unsafe_code)]

//! `sigmaos-i18n` — i18n CLI: translate, plural-select, direction, locales.

use sigmaos_i18n_lib::{plural_form, I18n, Locale};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
sigmaos-i18n — internationalization toolkit

USAGE:
    sigmaos-i18n [OPTIONS] <COMMAND>

COMMANDS:
    tr <LOCALE> <KEY> [--catalog DIR] [--context CTX] [--plural N] [--arg K=V]... [--json]
    plural <LANG> <N> [--json]
    direction <LOCALE> [--json]
    locales [--catalog DIR] [--json]
    fallback <LOCALE> [--json]

OPTIONS:
    --catalog DIR   Directory containing <locale>.po files
                    (default: ./i18n or $SIGMAOS_I18N_DIR)
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-i18n: {e}");
            ExitCode::FAILURE
        }
    }
}

fn catalog_dir(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--catalog") {
        if let Some(v) = args.get(i + 1) {
            return PathBuf::from(v);
        }
    }
    std::env::var("SIGMAOS_I18N_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("./i18n"))
}

fn positional(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    const VAL_FLAGS: &[&str] = &[
        "--catalog",
        "--context",
        "--plural",
        "--locale",
        "--key",
        "--arg",
    ];
    while i < args.len() {
        let a = &args[i];
        if a.starts_with("--") {
            i += if VAL_FLAGS.contains(&a.as_str()) {
                2
            } else {
                1
            };
            continue;
        }
        if a.starts_with('-') {
            i += 1;
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    out
}

fn opt_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn opt_values(args: &[String], flag: &str) -> Vec<String> {
    args.iter()
        .enumerate()
        .filter(|(_, a)| a.as_str() == flag)
        .filter_map(|(i, _)| args.get(i + 1).cloned())
        .collect()
}

fn parse_locale(s: &str) -> Result<Locale, String> {
    Locale::parse(s).map_err(|e| format!("invalid locale '{s}': {e}"))
}

fn run(args: &[String]) -> Result<(), String> {
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        print!("{USAGE}");
        return Ok(());
    }
    let pos = positional(args);
    let cmd = pos.first().map(String::as_str).unwrap_or("");
    let rest = &pos[1..];
    let json = args.iter().any(|a| a == "--json");
    let mut i18n = I18n::new(catalog_dir(args));

    match cmd {
        "tr" => {
            let locale = parse_locale(rest.first().ok_or("tr needs <LOCALE> <KEY>")?)?;
            let key = rest.get(1).ok_or("tr needs <KEY>")?;
            let n = opt_value(args, "--plural").and_then(|v| v.parse::<i64>().ok());
            let ctx = opt_value(args, "--context");
            let t = i18n
                .tr_ctx(&locale, ctx.as_deref(), key, n)
                .map_err(|e| e.to_string())?;
            let text = I18n::interpolate(
                &t.text,
                &opt_values(args, "--arg")
                    .iter()
                    .filter_map(|kv| {
                        kv.split_once('=')
                            .map(|(a, b)| (a.to_string(), b.to_string()))
                    })
                    .collect::<Vec<_>>(),
            );
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "text": text, "locale_used": t.locale_used,
                        "found": t.found, "plural_form": t.plural_form,
                    })
                );
            } else {
                println!("{text}");
                eprintln!("# locale={} found={}", t.locale_used, t.found);
            }
        }
        "plural" => {
            let lang = rest.first().ok_or("plural needs <LANG> <N>")?;
            let n: i64 = rest
                .get(1)
                .ok_or("plural needs <N>")?
                .parse()
                .map_err(|_| "N must be an integer".to_string())?;
            let form = plural_form(lang, n);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"lang": lang, "n": n, "form": form.as_str()})
                );
            } else {
                println!("{}", form.as_str());
            }
        }
        "direction" => {
            let locale = parse_locale(rest.first().ok_or("direction needs <LOCALE>")?)?;
            let d = I18n::direction(&locale);
            if json {
                println!(
                    "{}",
                    serde_json::json!({"locale": locale.to_string(), "direction": d})
                );
            } else {
                println!("{d}");
            }
        }
        "locales" => {
            let locs = i18n.available_locales().map_err(|e| e.to_string())?;
            if json {
                println!("{}", serde_json::to_string_pretty(&locs).unwrap());
            } else {
                for l in &locs {
                    println!("{l}");
                }
                println!("-- {} locale(s)", locs.len());
            }
        }
        "fallback" => {
            let locale = parse_locale(rest.first().ok_or("fallback needs <LOCALE>")?)?;
            let chain: Vec<String> = locale
                .fallback_chain()
                .iter()
                .map(|l| l.to_string())
                .collect();
            if json {
                println!("{}", serde_json::to_string_pretty(&chain).unwrap());
            } else {
                for c in &chain {
                    println!("{c}");
                }
            }
        }
        _ => {
            print!("{USAGE}");
            return Err(format!("unknown command '{cmd}'"));
        }
    }
    Ok(())
}
