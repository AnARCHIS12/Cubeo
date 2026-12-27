# Changelog

## Unreleased

Reliability fixes taken from the original project:

- A start that is refused no longer replaces your automatic snapshots, and a forwarded port already in use is reported first.
- Restoring a snapshot after an interruption keeps its origin, and disks of an interrupted machine can be worked on once it is stopped.
- The files of a running download cannot be deleted.
- Guided Windows setup checks the answers before preparing anything, and limits the user name to 20 characters.
- Windows 3.11, NT Server and Server 2003 machines no longer get the guest agent channel.
- Fixes in the serial terminal.
- Support bundles no longer contain the notes of your machines.

- Cubeo is for Linux only. The FreeBSD build and packaging are removed, since no machine could run there. FreeBSD can still be installed in a machine.

## 0.1.3 (2026-12-25)

Changes taken from the original project:

- On Linux, the QEMU and TPM processes of a machine are limited to the files they need, where the kernel supports it. Machines with a passed-through device, sound, 3D display, floppy or the bridge helper are not limited this way.
- Type the host clipboard's text into a machine from the Keys menu, on Linux too.
- The console only redraws the parts of the screen that change.
- Safer file transfers with a machine, and a whole folder can be sent from the command line.
- Disks with ordinary file names can be imported.
- Fixes for snapshots, clones, suspend and settings saved only in part.
- Import a QCOW2 disk or a libvirt machine. Export a machine to a `.boxcraft` file and import it, from the command line and the window. A disk image over 8 GiB cannot be exported yet.
- Drag folders into a running machine, and copy files or folders back from it.
- Share the microphone with a machine. It is off by default and needs sound.
- More of the window in French, Spanish and Esperanto, including the machine details and most settings. Some texts are still in English.
- Named virtual networks with their own subnet, address range and domain.

These additions are checked by automated tests. They have not all been tried with a real guest.

## 0.1.2 (2026-12-25)

- The programs are now called `cubeo`, `cubeo-cli` and `cubeo-server`. With the deb and rpm packages, `boxcraft-cli` and `boxcraft-server` still work.
- Experimental: plug a USB device into a running machine, except keyboards, storage and hubs. Not tried yet with a physical device.
- Add up to three more network adapters to a machine.
- Open the console in a window of its own, beside a live preview.
- A new look for the settings, preferences and the new machine wizard, with guest logos.
- Parts of the interface are translated into French, Spanish and Esperanto.
- Fixes for disconnected and isolated networks.
- The deb and rpm packages no longer add the original project's software repository. If version 0.1.1 added it and you do not use other software from that project, remove `artcraft.sources` from `/etc/apt/sources.list.d` or `artcraft.repo` from `/etc/yum.repos.d`.

## 0.1.1 (2026-12-24)

- Secondary screens open as framed dialogs.
- Cubeo replaces the old name in more places.
- Updates and release files use the Cubeo name.
