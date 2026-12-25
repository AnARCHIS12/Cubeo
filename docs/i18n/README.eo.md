# Cubeo

<p align="center"><img src="../../assets/app-icon/cubeo.svg" width="128" alt="Cubeo"></p>

Cubeo estas simpla programo por krei kaj ruli virtualajn maŝinojn.
Ĝi estas forko de BoxCraft, por Linux kaj FreeBSD.

![status](../../docs/assets/badge-status.svg) ![version](../../docs/assets/badge-version.svg) ![license](../../docs/assets/badge-license.svg) ![platform](../../docs/assets/badge-platform.svg)

[English](../../README.md) · [Français](README.fr.md) · [Español](README.es.md) · Esperanto · **[Retejo](https://anarchis12.github.io/Cubeo/)**

> La tradukoj estas nekompletaj: la tradukado daŭras. [Vi povas kontribui](https://github.com/AnARCHIS12/Cubeo/issues/1).

![La fenestro de Cubeo kun kvar virtualaj maŝinoj](../../docs/manager.png)

## Rapida komenco

Necesas Rust 1.95 aŭ pli nova, Git, QEMU kaj aliro al `/dev/kvm`.

```sh
git clone https://github.com/AnARCHIS12/Cubeo.git && cd Cubeo && cargo run --release --locked
```

## Kion ĝi faras

| | |
| --- | --- |
| Krei maŝinon | el ISO-dosiero aŭ per gvidata instalo |
| Importi | VirtualBox, VMware, OVA kaj diskbildojn |
| Momentfotoj | konservi kaj restarigi staton |
| Komuna tondujo | kun gasto, kiu havas `spice-vdagent` |
| Komandlinio | `cubeo-cli` faras la samon sen fenestro |

## Stato

Antaŭeldono: ankoraŭ ne stabila. Testita sur Linux x86-64; FreeBSD ne estas testita.

## Kontribui

Cimraportoj, tradukoj kaj kodo estas bonvenaj: vidu la [gvidilon por kontribui](../../CONTRIBUTING.md).

## Permesilo

[MIT](../../LICENSE-MIT) aŭ [Apache-2.0](../../LICENSE-APACHE). Bazita sur [BoxCraft](https://github.com/storytold/boxcraft). Aliaj rajtigiloj: [ATTRIBUTION.md](../../ATTRIBUTION.md).
