# Security Policy

## Reporting a Vulnerability

**Do not report security vulnerabilities in public GitHub Issues.**

Please use [**GitHub Security Advisories**](https://github.com/zetxxs/display-deck/security/advisories/new) to report any vulnerability privately.

## Scope & Guarantees

- **Zero Telemetry & Zero Network**: DisplayDeck runs 100% locally on Windows (`Win32 CCD API`, `Core Audio`, `HKCU\...\Run`, `%APPDATA%\DisplayDeck\`). It does not open sockets or phone home.
- **Official Binaries**: Only trust binaries built from this repository's official [GitHub Releases](https://github.com/zetxxs/display-deck/releases) and verified against `SHA256SUMS.txt`.
