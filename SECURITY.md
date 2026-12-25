# Security Policy — SigmaOS-i18n

## Reporting

Report suspected vulnerabilities privately to the repository maintainers via
GitHub Security Advisories on `AaryanSinghChauhan09/SigmaOS-i18n`.
Do not open public issues for unpatched security bugs.

## Scope

This component handles locale data and keyboard layouts. Malformed locale
files causing parser crashes and layout-file injection are in scope.

## Practices

- No hardcoded secrets; credentials via env vars or the SigmaOS secret manager.
- Secure defaults: fail closed on invalid locale data, bounded parsers, atomic writes.
- `#![forbid(unsafe_code)]` enforced at crate root.
