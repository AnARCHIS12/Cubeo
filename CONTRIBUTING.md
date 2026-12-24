# Contributing to Cubeo

Every kind of help is welcome: a bug report, an idea, a translation or code.

## Report a problem

Open an [issue](https://github.com/AnARCHIS12/Cubeo/issues) and say what you did, what you expected and what happened. Add your distribution and the guest system. Remove personal paths, names and passwords from logs. For a security problem, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

## Change the code

You need Rust 1.95 or newer, Git and QEMU.

```sh
git clone https://github.com/AnARCHIS12/Cubeo.git && cd Cubeo && cargo run
```

Before a pull request, keep one subject per change and run:

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

Say in the pull request what you ran and what you could not try.

## Translate

The README translations are in [docs/i18n](docs/i18n). Keep the four languages in step.

## Ground rules

Cubeo runs on Linux and FreeBSD. Never copy code, pictures or text from another product, and never add proprietary software, guest images or keys. Contributions are under the [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) licence.
