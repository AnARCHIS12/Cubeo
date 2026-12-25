# Cubeo

<p align="center"><img src="../../assets/app-icon/cubeo.svg" width="128" alt="Cubeo"></p>

Cubeo es un programa sencillo para crear y ejecutar máquinas virtuales.
Es un fork de BoxCraft, para Linux y FreeBSD.

![status](../../docs/assets/badge-status.svg) ![version](../../docs/assets/badge-version.svg) ![license](../../docs/assets/badge-license.svg) ![platform](../../docs/assets/badge-platform.svg)

[English](../../README.md) · [Français](README.fr.md) · Español · [Esperanto](README.eo.md) · **[Sitio web](https://anarchis12.github.io/Cubeo/)**

> Las traducciones están incompletas: la traducción está en curso. [Puedes contribuir](https://github.com/AnARCHIS12/Cubeo/issues/1).

![La ventana de Cubeo con cuatro máquinas virtuales](../../docs/manager.png)

## Inicio rápido

Se necesita Rust 1.95 o posterior, Git, QEMU y acceso a `/dev/kvm`.

```sh
git clone https://github.com/AnARCHIS12/Cubeo.git && cd Cubeo && cargo run --release --locked
```

## Qué hace

| | |
| --- | --- |
| Crear una máquina | desde un archivo ISO o una instalación guiada |
| Importar | VirtualBox, VMware, OVA e imágenes de disco |
| Instantáneas | guardar y restaurar un estado |
| Portapapeles | con un invitado que tenga `spice-vdagent` |
| Línea de órdenes | `cubeo-cli` hace lo mismo sin ventana |

## Estado

Versión preliminar: aún no es estable. Probado en Linux x86-64; FreeBSD no se ha probado.

## Contribuir

Avisos de fallos, traducciones y código son bienvenidos: consulta la [guía para contribuir](../../CONTRIBUTING.md).

## Licencia

[MIT](../../LICENSE-MIT) o [Apache-2.0](../../LICENSE-APACHE). Basado en [BoxCraft](https://github.com/storytold/boxcraft). Créditos: [ATTRIBUTION.md](../../ATTRIBUTION.md).
