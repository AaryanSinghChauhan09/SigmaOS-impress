# SigmaOS-impress

> SigmaOS-impress CLI — front-end over the `SigmaOS_impress` integration library

Presentation-editor integration for SigmaOS: template management,
launch/status helpers, and version reporting for the impress component.

## Details

- **Kind:** binary + library (`SigmaOS-impress` / `SigmaOS_impress`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-impress <launch|status|version|templates>
sigmaos-impress --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-office](https://github.com/AaryanSinghChauhan09/SigmaOS-office)
- [SigmaOS-writer](https://github.com/AaryanSinghChauhan09/SigmaOS-writer)
