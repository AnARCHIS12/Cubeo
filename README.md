# Cubeo

<p align="center"><img src="assets/app-icon/cubeo.svg" width="128" alt="Cubeo"></p>

Cubeo is a simple program to create and run virtual machines.
It is a fork of BoxCraft, for Linux and FreeBSD.

![status](docs/assets/badge-status.svg) ![version](docs/assets/badge-version.svg) ![license](docs/assets/badge-license.svg) ![platform](docs/assets/badge-platform.svg)

English · [Français](docs/i18n/README.fr.md) · [Español](docs/i18n/README.es.md) · [Esperanto](docs/i18n/README.eo.md) · **[Website](https://anarchis12.github.io/Cubeo/)**

> The translations are incomplete: translation is in progress. [Help is welcome](https://github.com/AnARCHIS12/Cubeo/issues/1).

![The Cubeo window with four virtual machines](docs/manager.png)

## Quick start

You need Rust 1.95 or newer, Git, QEMU and access to `/dev/kvm`.

```sh
git clone https://github.com/AnARCHIS12/Cubeo.git && cd Cubeo && cargo run --release --locked
```

## What it does

| | |
| --- | --- |
| Create a machine | from an ISO file or a guided install |
| Import | VirtualBox, VMware, OVA and disk images |
| Snapshots | save and restore a state |
| Clipboard | with a guest running `spice-vdagent` |
| Command line | `cubeo-cli` does the same without a window |

## Status

Pre-release: not stable yet. Tried on Linux x86-64; FreeBSD has not been tried.

## Contributing

Bug reports, translations and code are welcome: see the [contributing guide](CONTRIBUTING.md).

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE). Based on [BoxCraft](https://github.com/storytold/boxcraft). Credits: [ATTRIBUTION.md](ATTRIBUTION.md).
