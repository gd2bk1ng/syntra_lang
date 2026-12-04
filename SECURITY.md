# Security Policy

## Project status

SyntraLang is pre-alpha research and engineering software. It is not a production sandbox, secure execution environment, or security boundary. Do not use it to execute untrusted programs or protect sensitive host resources.

## Reporting a vulnerability

Please use GitHub's private vulnerability reporting where available:
https://github.com/gd2bk1ng/syntra_lang/security/advisories/new

Do not publish credentials, exploit details, private data, or weaponized proof-of-concept material in public issues. If private reporting is unavailable, open a minimal public issue asking for a private contact path without disclosing exploit details.

## Security-sensitive areas

Reports are especially important for:
- parser panics, unbounded resource consumption, or malformed-input denial of service;
- structural validation bypasses or invalid proof-state construction;
- semantic verifier soundness gaps;
- invocation identity, ownership, lifecycle, and cross-registry isolation;
- capability transfer, return, abandonment, or irreversible-consumption invariants;
- accidental authority grants from source syntax;
- unsafe provider, host, filesystem, network, or credential boundaries.

## Design expectations

Syntax does not grant authority. Static verification is not runtime authorization. Runtime capability state must remain distinct from semantic bookkeeping. Sensitive host effects require explicit trusted enforcement and audit. Model providers must not receive unrestricted internal state or credentials.

## Supported versions

No stable release/support promise is made while the project is pre-alpha. Please include the exact commit SHA, toolchain, operating system, reproduction, and impact assessment in a report.
