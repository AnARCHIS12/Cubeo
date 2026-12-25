# Cubeo

<p align="center"><img src="../../assets/app-icon/cubeo.svg" width="128" alt="Cubeo"></p>

Cubeo est un programme simple pour créer et lancer des machines virtuelles.
C'est un fork de BoxCraft, pour Linux et FreeBSD.

![status](../../docs/assets/badge-status.svg) ![version](../../docs/assets/badge-version.svg) ![license](../../docs/assets/badge-license.svg) ![platform](../../docs/assets/badge-platform.svg)

[English](../../README.md) · Français · [Español](README.es.md) · [Esperanto](README.eo.md) · **[Site web](https://anarchis12.github.io/Cubeo/)**

> Les traductions sont incomplètes : la traduction est en cours. [Vous pouvez contribuer](https://github.com/AnARCHIS12/Cubeo/issues/1).

![La fenêtre de Cubeo avec quatre machines virtuelles](../../docs/manager.png)

## Démarrage rapide

Il faut Rust 1.95 ou plus récent, Git, QEMU et un accès à `/dev/kvm`.

```sh
git clone https://github.com/AnARCHIS12/Cubeo.git && cd Cubeo && cargo run --release --locked
```

## Ce que ça fait

| | |
| --- | --- |
| Créer une machine | depuis un fichier ISO ou une installation guidée |
| Importer | VirtualBox, VMware, OVA et images de disque |
| Instantanés | enregistrer et restaurer un état |
| Copier-coller | avec un invité qui a `spice-vdagent` |
| Ligne de commande | `cubeo-cli` fait la même chose sans fenêtre |

## État

Pré-version : pas encore stable. Essayée sur Linux x86-64 ; FreeBSD n'a pas été essayé.

## Contribuer

Signalements, traductions et code sont les bienvenus : voir le [guide de contribution](../../CONTRIBUTING.md).

## Licence

[MIT](../../LICENSE-MIT) ou [Apache-2.0](../../LICENSE-APACHE). Basé sur [BoxCraft](https://github.com/storytold/boxcraft). Crédits : [ATTRIBUTION.md](../../ATTRIBUTION.md).
