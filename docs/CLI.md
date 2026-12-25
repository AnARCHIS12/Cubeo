# Command line

`cubeo-cli` does what the window does, on the same library. This page is written by `scripts/cli-doc.py` from the program's own help.

```bash
cubeo-cli list
cubeo-cli create Debian --iso debian.iso --cpus 2 --memory-mib 4096 --disk-gib 32
cubeo-cli status UUID
```

## All commands

```text
Manage Cubeo definitions and inspect the host

Usage: cubeo-cli [OPTIONS] <COMMAND>

Commands:
  mcp                Serve the local Cubeo MCP tools over stdio. Read-only by default. Needs --automation-read-root and --automation-write-root: tools take host files only inside them
  host               Report the native virtualization backend and its availability, and which QEMU is in use
  licenses           List the third-party software bundled with Cubeo, its licences and where its source is
  credits            List the contributors and AI models credited in this copy. Built in, nothing is fetched
  check              Create and immediately release an empty VM. No guest code is run
  plan               Suggest editable hardware and guest settings from a local ISO
  inspect            Preview an OVF or the first descriptor of an OVA without extraction, a portable .boxcraft archive, a .vbox, .vmx or libvirt .xml machine, or a standalone .img, .raw, .qcow2, .vdi, .vhd or .vmdk disk. Nothing is copied, started or changed
  import-archive     Import a verified portable native .boxcraft archive with its disks, offline snapshot tree, and portable machine settings. Leaves the imported machine powered off and disconnected
  import-appliance   Import one local raw or stream-optimized VMDK appliance as a QEMU disk machine. Leaves it powered off and disconnected. `inspect` shows what the appliance declares and what an import does not carry
  import-disk        Copy a standalone raw, QCOW2, VDI, VHD or sparse VMDK disk into a new powered-off, disconnected QEMU machine
  import-virtualbox  Copy a trusted cold VirtualBox machine with nearby disks into a new QEMU disk machine
  import-vmware      Copy a trusted cold VMware machine with one nearby single-file growable disk into a new QEMU disk machine
  import-libvirt     Copy a trusted cold libvirt/QEMU domain XML (such as from GNOME Boxes or virt-manager) with 1 to 4 local file disks into a new powered-off, disconnected QEMU disk machine
  live               Boot a disposable ISO (no disks or network). Wait for exit. On Linux the guest has no window: reconnect from the Cubeo desktop or use capture, send-key and power with the same ID
  disk               Allocate a new sparse disk. Optionally recover a previously interrupted allocation
  disk-encryption    Show whether a machine's disk is encrypted, or change that while it is powered off (Linux x86-64). Passphrases are read as lines from a pipe and never saved. Memory, snapshots with memory and EFI variables are not covered, and the old copy of the disk is not wiped from free space
  resize             Grow a powered-off QEMU disk to a larger capacity. Never shrinks. Delete its snapshots first
  data-disk          List a machine's data disks. Add an empty one of a size in GiB, or delete one for good, while the machine is powered off (Linux x86-64, or a QEMU disk on an Apple silicon Mac). Offline snapshots cover data disks; clones do not
  optical            Show the ISO kept in a machine's optical drive on this computer, save one or clear it (Linux x86-64, or a QEMU disk on an Apple silicon Mac). A start from disk inserts it and still boots the disk. The path is not stored in the library
  start              Start in the background. On Windows wait instead: in VMConnect for a Hyper-V disk, with no window for a QEMU disk. Optionally boot a manual installer once with the writable disk attached
  install            Install a catalog image that has a guided recipe, or stock English (United States) Windows 11 media (x64 on Linux, Arm64 on an Apple silicon Mac), unattended onto a new disk. Read one password line from a pipe
  macos-image        Describe Apple's latest macOS restore image for this Mac with Apple silicon, or a local .ipsw: its version, its download size and the least a guest needs. Nothing is downloaded
  macos-download     Download Apple's latest macOS restore image for this Mac into a folder, from Apple's servers. macos-image says how large it is first
  install-macos      Install macOS on a machine labelled macOS, onto a new Apple Virtualization disk (a Mac with Apple silicon). The guest gets Apple's paravirtualized GPU with Metal. Without --user, start the machine afterwards and finish Setup Assistant, which shows Apple's licence, in the desktop's console
  autostart          Start every powered-off machine marked with --autostart true, in the background, one after another (Linux x86-64 disk guests). Cubeo has no service that runs before login: call this from your own login script. A machine that fails to start is listed under `failed` and the others still start
  sync-time          Set a running disk guest's clock from this computer's, for example after the host slept (on a Linux x86-64 or Apple silicon host). The guest must run qemu-guest-agent. `power UUID resume` does this by itself
  status             Query the persistent session and last installer state
  log                Print the troubleshooting log of a disk guest: start, stop and failure lines and QEMU startup messages
  support-bundle     Write a redacted support bundle (ZIP) for the whole library or one machine. Nothing is sent anywhere. --dry-run prints every entry in full and writes nothing
  serial-log         Print the last 64 KiB a disk guest wrote to its serial port (Linux x86-64 or a QEMU disk on an Apple silicon Mac, serial set to log or socket). The guest chooses this text. It can contain secrets
  serial-socket      Print the private Unix socket of a disk guest's serial port (Linux x86-64 or a QEMU disk on an Apple silicon Mac, serial set to socket). On macOS, a long path also gets a directory and relative path for local tools. One client at a time
  serial-send        Type text on a running disk guest's serial port (serial set to socket) and print the lines it writes back. Connects to the socket, sends, reads for --wait-ms and lets go. Refused while another program holds the socket
  activity           Read CPU count, memory, disk I/O counters and device presence for the current boot
  memory             Set the memory target in MiB of a running Linux disk guest started with --balloon true, between a quarter of its memory (256 MiB at least) and all of it. Prints what the guest holds right after; `activity` follows it
  remote-display     Show, set or turn off the remote display of a QEMU disk guest on Linux or an Apple silicon Mac: a VNC listener for other clients. VNC's password is weak (8 characters) and the traffic is not encrypted, so keep 127.0.0.1 and use an SSH tunnel. --port saves the setting and opens nothing. --password-stdin opens it on a running guest with one 8-character line from a pipe, and is needed again after each start: the password is never saved
  forward            Show or replace local NAT port rules. Repeat --rule tcp:2222:22 to set multiple rules
  auto-snapshot      Show or set how many automatic snapshots a disk guest keeps (Linux x86-64, or a QEMU disk on an Apple silicon Mac). One is taken before each start from disk and the oldest automatic ones are deleted. --keep 0 turns them off
  share              Show or replace host folders a disk guest may mount on a Linux x86-64 or Apple silicon host. Repeat --folder docs=/host/folder (read-only) or docs:rw=/host/folder. Prints the mount command to run in the guest
  floppy             Show the floppy image kept in a machine's drive A: on this computer, save one or clear it (x86 QEMU disk guests on Linux x86-64 or an Apple silicon Mac). A start from disk boots the floppy first. A guest running with a floppy drive gets the new disk, or an empty drive, at once: use this to swap disks during an installation. Write-protected unless --writable
  device             Connect or disconnect the virtual cable, or request optical ejection
  network-delay      Change the packet delay of a running Linux disk guest now, for this session only: packets are held and released together every MS milliseconds, 0 (off) to 1000. Save it with edit --network-delay-ms
  power              Send a power command to a disk guest. Off and reset require --confirm
  suspend            Suspend a running QEMU disk guest to disk: save its memory and devices in its folder and stop it. `start UUID` resumes it where it was. --discard deletes the saved state of a suspended guest instead, which then starts from its disk as after a power cut. Not for Apple or Hyper-V disks
  clone              Make an independent, powered-off copy of a disk guest without snapshot history
  export-disk        Export a stopped QEMU disk as VDI, VHD or VMDK, selected by the filename extension. The result lists what the file holds and what it leaves out
  export-appliance   Export a powered-off BIOS or UEFI machine, x86, x86-64 or Arm64, as OVA or loose OVF, without snapshots, network configuration or the UEFI variables file. The result lists what is left out
  export-archive     Export a powered-off QEMU machine as a portable native .boxcraft archive carrying its system and data disks, offline snapshot DAG, and sanitized portable hardware settings. TPM secrets and host-local settings are never exported
  send-key           Press one guest key, such as enter, up, esc or f12, alone or with ctrl, alt, shift or super held: shift+f10, ctrl+c, alt+f4, ctrl+alt+f3, super. A key is a name, a lowercase letter, a digit or an unshifted US-keyboard symbol. Ctrl+alt+delete requires --confirm
  usb-attach         Plug a host USB device, an id from `devices`, into a running disk guest. Keyboards, storage and hubs are refused, and your account needs read and write access to the device
  usb-detach         Unplug a device that `usb-attach` plugged in
  type-text          Type text into a running background guest as key presses on a US keyboard: printable ASCII, Tab and line breaks, up to 2,000 characters. A line break presses Enter. Nothing is typed when the text holds any other character
  click              Click a pointer button at a pixel of a running background guest's display, as `capture` shows it
  drag               Press the left pointer button at one pixel of a running background guest's display, move to another and release there
  scroll             Turn the pointer wheel over a pixel of a running background guest's display: NOTCHES down when positive, up when negative, at most 30
  capture            Save a guest-only PNG without interrupting the desktop console
  wait-display       Wait until a running guest's display changes, or until it has stopped changing, and say which happened. `reached` is false when the timeout passed first
  capture-traffic    Record a running disk guest's network traffic as a pcap file for tcpdump or Wireshark (Linux x86-64). Files go to the captures folder inside the machine's private folder and stop at 256 MiB. They hold everything the guest sent and received, including passwords and personal data sent without encryption. Keep them private. Delete takes the file name that list prints. Each finished capture is listed with its frame count, first and last frame time, bytes and most common protocols, or the reason it has none
  send-file          Copy one host file of up to 64 MiB to a new path in a running disk guest. The guest must run qemu-guest-agent
  send-dir           Copy one host directory (up to 64 MiB, 256 files, depth 16, rejecting all symbolic links) into a POSIX directory inside a running disk guest through qemu-guest-agent
  fetch-file         Copy one guest file of up to 64 MiB from a running disk guest to a new host path. The guest must run qemu-guest-agent
  fetch-dir          Copy one POSIX guest directory (up to 64 MiB, 256 files, depth 16, rejecting symbolic links) from a running disk guest to a new host directory through qemu-guest-agent
  guest-info         Ask qemu-guest-agent in a running disk guest for its OS, hostname and IP addresses. Fails within a few seconds when no agent answers
  guest-exec         Run one command in a running disk guest through qemu-guest-agent and print its exit code and up to 1 MiB of each output stream. Waits up to 60 seconds. Put the command after `--`
  snapshot           Work with QEMU disk snapshots (covering the system disk, attached data disks, UEFI variables and portable hardware settings while powered off), or on Windows full copies of a powered-off Hyper-V disk. On a running single-disk Linux BIOS guest they include memory. Restore and delete require --confirm. Rename takes --to. Describe takes --description. Both need a powered-off guest
  network            Manage library-defined named virtual networks (NAT, Isolated or Internal segments)
  bridges            List what a Bridged disk guest can join here: host bridges and tap devices this account owns on Linux, Hyper-V virtual switches on Windows. Each one that cannot be used says why and what an administrator would change. Reads only: Cubeo never creates a bridge, tap or switch, or edits network configuration
  devices            List Linux USB and display devices and reasons for blocked assignments
  gpu-readiness      Report what GPU passthrough still needs on this Linux host, with the host steps for each adapter and what is already done, or on Windows which GPUs Hyper-V can partition for a guest. Reads only and changes nothing: you run the steps. Not yet checked on physical GPUs
  3d-readiness       Report whether a 3D display (--display virgl or venus) can start on this host: QEMU's 3D adapter and offscreen display, the render nodes and the default one. Asks QEMU for its help text and changes nothing
  gpu-drivers        Copy this computer's GPU driver into a running Windows guest that has a Hyper-V GPU partition, through the Guest Service Interface, into C:\Windows\System32\HostDriverStore\FileRepository. Restart the guest afterwards. Windows hosts only; nothing runs in the guest and nothing is installed on the host
  catalog            List pinned images without contacting the network
  download           Download or verify catalog media without booting it
  list               List machine definitions, ungrouped first and then by group, favorites first in each. `created` and `last_started` are seconds since the Unix epoch. `last_started` is local to this computer
  guest-tools        Show the guest packages QEMU features rely on and the install commands for this machine's guest OS
  create             Save a definition without allocating any disks
  edit               Change only the supplied fields of a definition
  config             Print one machine's definition as JSON. Replace its settings from a file, explain each setting in plain words, or preview the QEMU arguments
  remove             Forget a definition by UUID. Without --delete-files the machine's folder and disk stay on this computer: the result says where and how large. --delete-files --confirm also deletes that folder for good, with the disk of any engine, its snapshots, firmware variables, TPM state, saved state and logs, and reports `bytes_freed`. It cannot be undone, and is refused while the machine runs or its folder holds a file Cubeo did not put there
  media              List every disk and disc this library keeps or points at: its kind, path, capacity, host space, format, the machines that use it and why it can or cannot be deleted. `media remove` and `media empty-trash` delete for good, only what no machine uses and only inside the library's own folders
  kept-disks         List the machine folders of this library that no definition points to, as `remove` leaves them, with the space each takes on this computer and the name, guest, CPUs and memory of the definition `remove` saved there. Reads only. --delete UUID --confirm deletes one folder for good, whole, with the disk of any engine, and reports `bytes_freed`; it also finishes a deletion that stopped (`partly_deleted`). --restore UUID makes one a powered-off machine again in place, disconnected from the network; nothing is copied. --name renames it, and a folder kept before definitions were saved needs one
  remote             Use an SSH-configured host instead of this computer: a Cubeo provider, or a node that answers pvesh (compatible with Proxmox VE; untested against a real node)
  preferences        Print the application preferences as JSON, with the file they are saved in. They are per user, not part of a library: what a new machine starts with, which library opens without --library, and how the desktop checks for updates, closes and asks. `set` and `reset` change them, checked as the desktop checks
  rpc                Serve read-only, line-delimited JSON-RPC on stdin and stdout
  rest               Serve the local REST API on 127.0.0.1 until stopped. Read-only by default, no TLS. Every request needs the bearer token from the token file
  help               Print this message or the help of the given subcommand(s)

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
  -V, --version            Print version
```

## mcp

```text
Serve the local Cubeo MCP tools over stdio. Read-only by default. Needs --automation-read-root and --automation-write-root: tools take host files only inside them

Usage: cubeo-cli mcp [OPTIONS]

Options:
      --automation-read-root <DIR>   Existing folder tools may read installer media from. Repeat for more. Required
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --automation-write-root <DIR>  Existing folder tools may write downloads to. Required
      --machine <MACHINE>            Restrict inventory and operations to one existing machine UUID
      --allow-write                  Allow library changes, disk allocation, power actions and snapshot edits
      --allow-capture                Allow viewing the current console of a running managed VM
      --allow-input                  Allow keys, typed text and pointer gestures in the selected machine. Requires --machine
      --allow-library-input          Allow keys, typed text and pointer gestures in every machine of the library, including machines the session creates. With --machine it covers that machine only
      --allow-guest-agent            Allow guest information, commands and file copies through the QEMU guest agent in the selected machine. Requires --machine. Commands run as the agent's user, usually root
      --allow-library-guest-agent    Allow the guest agent tools in every machine of the library. With --machine it covers that machine only
  -h, --help                         Print help
```

## host

```text
Report the native virtualization backend and its availability, and which QEMU is in use

Usage: cubeo-cli host [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## licenses

```text
List the third-party software bundled with Cubeo, its licences and where its source is

Usage: cubeo-cli licenses [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --show <FILE>        Print one licence file the list names
  -h, --help               Print help
```

## credits

```text
List the contributors and AI models credited in this copy. Built in, nothing is fetched

Usage: cubeo-cli credits [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## check

```text
Create and immediately release an empty VM. No guest code is run

Usage: cubeo-cli check [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## plan

```text
Suggest editable hardware and guest settings from a local ISO

Usage: cubeo-cli plan [OPTIONS] <ISO>

Arguments:
  <ISO>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## inspect

```text
Preview an OVF or the first descriptor of an OVA without extraction, a portable .boxcraft archive, a .vbox, .vmx or libvirt .xml machine, or a standalone .img, .raw, .qcow2, .vdi, .vhd or .vmdk disk. Nothing is copied, started or changed

Usage: cubeo-cli inspect [OPTIONS] <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## import-archive

```text
Import a verified portable native .boxcraft archive with its disks, offline snapshot tree, and portable machine settings. Leaves the imported machine powered off and disconnected

Usage: cubeo-cli import-archive [OPTIONS] --trust-source <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>        
      --trust-source       Proceed after reviewing `inspect` for this untrusted archive source
  -h, --help               Print help
```

## import-appliance

```text
Import one local raw or stream-optimized VMDK appliance as a QEMU disk machine. Leaves it powered off and disconnected. `inspect` shows what the appliance declares and what an import does not carry

Usage: cubeo-cli import-appliance [OPTIONS] --trust-source <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>                  
      --architecture <ARCHITECTURE>  Architecture of the system disk: x86, x86_64 or aarch64. Needed when the appliance does not say
      --firmware <FIRMWARE>          Firmware used by the original VM: bios or uefi. Needed when the appliance does not say
      --guest <GUEST>                Guest label, in place of the appliance's. On Arm64 a label that starts with Windows gets an NVMe disk and a USB disc drive, and any other gets VirtIO
      --trust-source                 Proceed without authenticating OVF/OVA signatures or manifests
  -h, --help                         Print help
```

## import-disk

```text
Copy a standalone raw, QCOW2, VDI, VHD or sparse VMDK disk into a new powered-off, disconnected QEMU machine

Usage: cubeo-cli import-disk [OPTIONS] --architecture <ARCHITECTURE> --firmware <FIRMWARE> <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>                  
      --architecture <ARCHITECTURE>  Architecture of the system disk: x86, x86_64 or aarch64
      --firmware <FIRMWARE>          Firmware used by the original VM: bios or uefi. Arm64 is UEFI only
      --guest <GUEST>                Guest label, which a disk file does not record. On Arm64 a label that starts with Windows gets an NVMe disk and a USB disc drive, and any other gets VirtIO
  -h, --help                         Print help
```

## import-virtualbox

```text
Copy a trusted cold VirtualBox machine with nearby disks into a new QEMU disk machine

Usage: cubeo-cli import-virtualbox [OPTIONS] --architecture <ARCHITECTURE> --trust-source <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>                  Override the VM name stored in the source settings
      --architecture <ARCHITECTURE>  Guest architecture: use aarch64 for an Arm platform, or choose x86 or x86_64 for x86
      --fresh-snapshot-firmware      Accept fresh QEMU UEFI variables for every imported disk checkpoint; boot repair or a recovery key may be needed because source boot entries, keys and TPM state are not kept
      --trust-source                 Confirm the source VM is shut down and its settings and disk are trusted
  -h, --help                         Print help
```

## import-vmware

```text
Copy a trusted cold VMware machine with one nearby single-file growable disk into a new QEMU disk machine

Usage: cubeo-cli import-vmware [OPTIONS] --architecture <ARCHITECTURE> --trust-source <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>                  Override the VM name stored in the source settings
      --architecture <ARCHITECTURE>  Guest bitness: x86 or x86_64
      --trust-source                 Confirm the source VM is shut down and its settings and disk are trusted
  -h, --help                         Print help
```

## import-libvirt

```text
Copy a trusted cold libvirt/QEMU domain XML (such as from GNOME Boxes or virt-manager) with 1 to 4 local file disks into a new powered-off, disconnected QEMU disk machine

Usage: cubeo-cli import-libvirt [OPTIONS] --trust-source <PATH>

Arguments:
  <PATH>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>                  Override the VM name stored in the domain XML
      --architecture <ARCHITECTURE>  Guest architecture (inferred from the domain XML when declared)
      --trust-source                 Confirm the source VM is shut down and its domain XML and disks are trusted
  -h, --help                         Print help
```

## live

```text
Boot a disposable ISO (no disks or network). Wait for exit. On Linux the guest has no window: reconnect from the Cubeo desktop or use capture, send-key and power with the same ID

Usage: cubeo-cli live [OPTIONS] <ID> <ISO>

Arguments:
  <ID>   
  <ISO>  

Options:
      --library <LIBRARY>            Inventory file. Defaults to the per-user Cubeo data directory
      --usb <USB>                    
      --gpu <GPU>                    
      --emulate-with <EMULATE_WITH>  Use a trusted qemu-system-x86_64 executable for x86 BIOS software emulation. On an Apple silicon Mac an x86 machine is emulated without this, with QEMU from PATH, Homebrew or MacPorts
  -h, --help                         Print help
```

## disk

```text
Allocate a new sparse disk. Optionally recover a previously interrupted allocation

Usage: cubeo-cli disk [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>          Inventory file. Defaults to the per-user Cubeo data directory
      --recover                    
      --encrypt-stdin              Create the disk encrypted (Linux x86-64). Read one passphrase line from a pipe. It is not saved
      --engine <auto|qemu|native>  Which engine the new disk belongs to, fixed once it exists: auto (QEMU where it can run this machine, else the host's own), qemu, or native (Apple Virtualization on a Mac, Hyper-V on Windows). A named engine that cannot run the machine here is refused with the reason [default: auto]
  -h, --help                       Print help
```

## disk-encryption

```text
Show whether a machine's disk is encrypted, or change that while it is powered off (Linux x86-64). Passphrases are read as lines from a pipe and never saved. Memory, snapshots with memory and EFI variables are not covered, and the old copy of the disk is not wiped from free space

Usage: cubeo-cli disk-encryption [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --encrypt            Encrypt the disk. Read the new passphrase
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --decrypt            Remove the encryption. Read the current passphrase
      --change             Change the passphrase. Read the current passphrase, then the new one
  -h, --help               Print help
```

## resize

```text
Grow a powered-off QEMU disk to a larger capacity. Never shrinks. Delete its snapshots first

Usage: cubeo-cli resize [OPTIONS] <ID> <GIB>

Arguments:
  <ID>   
  <GIB>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## data-disk

```text
List a machine's data disks. Add an empty one of a size in GiB, or delete one for good, while the machine is powered off (Linux x86-64, or a QEMU disk on an Apple silicon Mac). Offline snapshots cover data disks; clones do not

Usage: cubeo-cli data-disk [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --add <GIB>          
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --remove <DISK_ID>   Detach this data disk and delete its file. Requires --confirm
      --confirm            
  -h, --help               Print help
```

## optical

```text
Show the ISO kept in a machine's optical drive on this computer, save one or clear it (Linux x86-64, or a QEMU disk on an Apple silicon Mac). A start from disk inserts it and still boots the disk. The path is not stored in the library

Usage: cubeo-cli optical [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --iso <ISO>          
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --clear              
  -h, --help               Print help
```

## start

```text
Start in the background. On Windows wait instead: in VMConnect for a Hyper-V disk, with no window for a QEMU disk. Optionally boot a manual installer once with the writable disk attached

Usage: cubeo-cli start [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --installer <INSTALLER>  
      --library <LIBRARY>      Inventory file. Defaults to the per-user Cubeo data directory
      --usb <USB>              
      --gpu <GPU>              
      --passphrase-stdin       Unlock an encrypted disk (Linux x86-64). Read one passphrase line from a pipe
  -h, --help                   Print help
```

## install

```text
Install a catalog image that has a guided recipe, or stock English (United States) Windows 11 media (x64 on Linux, Arm64 on an Apple silicon Mac), unattended onto a new disk. Read one password line from a pipe

Usage: cubeo-cli install [OPTIONS] --user <USER> --hostname <HOSTNAME> --password-stdin <ID> <ISO>

Arguments:
  <ID>   
  <ISO>  

Options:
      --library <LIBRARY>    Inventory file. Defaults to the per-user Cubeo data directory
      --user <USER>          
      --hostname <HOSTNAME>  
      --password-stdin       
      --online               Agree that this recipe downloads packages from its distribution's servers during setup. Needed only by online recipes
      --edition <EDITION>    Windows media: the edition as Setup names it, such as "Windows 11 Pro". Without it Setup asks in the console
      --product-key-stdin    Windows media: read a product key from a second line of the pipe. Without it Windows is installed without a key and is not activated
      --accept-license       Windows media: you accept the Microsoft Software License Terms. Without it Setup shows them in the console
      --unverified-media     Windows media: you compared the SHA-256 this command reports with the value Microsoft publishes, and you trust the file
      --no-virtio-drivers    Windows on an Arm64 machine: do not download or attach the VirtIO driver disc. Windows then has no network until its driver is added
  -h, --help                 Print help
```

## macos-image

```text
Describe Apple's latest macOS restore image for this Mac with Apple silicon, or a local .ipsw: its version, its download size and the least a guest needs. Nothing is downloaded

Usage: cubeo-cli macos-image [OPTIONS]

Options:
      --ipsw <IPSW>        
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## macos-download

```text
Download Apple's latest macOS restore image for this Mac into a folder, from Apple's servers. macos-image says how large it is first

Usage: cubeo-cli macos-download [OPTIONS] <DIRECTORY>

Arguments:
  <DIRECTORY>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## install-macos

```text
Install macOS on a machine labelled macOS, onto a new Apple Virtualization disk (a Mac with Apple silicon). The guest gets Apple's paravirtualized GPU with Metal. Without --user, start the machine afterwards and finish Setup Assistant, which shows Apple's licence, in the desktop's console

Usage: cubeo-cli install-macos [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --ipsw <IPSW>            A local restore image (.ipsw)
      --library <LIBRARY>      Inventory file. Defaults to the per-user Cubeo data directory
      --download <DIR>         Download Apple's latest restore image for this Mac into this folder first
      --user <USER>            Unattended setup, for a macOS 27 or later guest on a macOS 27 or later Mac: the account name the first boot makes. Reads the password as one line from a pipe and starts the guest in the background
      --full-name <FULL_NAME>  Unattended setup: the account's full name
      --password-stdin         
      --autologin              Unattended setup: log in to the account automatically at startup
      --remote-login           Unattended setup: turn on Remote Login (SSH) in the guest
      --accept-license         Unattended setup: you accept Apple's software licence agreement for macOS, which Setup Assistant would otherwise show you on the first boot
  -h, --help                   Print help
```

## autostart

```text
Start every powered-off machine marked with --autostart true, in the background, one after another (Linux x86-64 disk guests). Cubeo has no service that runs before login: call this from your own login script. A machine that fails to start is listed under `failed` and the others still start

Usage: cubeo-cli autostart [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## sync-time

```text
Set a running disk guest's clock from this computer's, for example after the host slept (on a Linux x86-64 or Apple silicon host). The guest must run qemu-guest-agent. `power UUID resume` does this by itself

Usage: cubeo-cli sync-time [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## status

```text
Query the persistent session and last installer state

Usage: cubeo-cli status [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## log

```text
Print the troubleshooting log of a disk guest: start, stop and failure lines and QEMU startup messages

Usage: cubeo-cli log [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## support-bundle

```text
Write a redacted support bundle (ZIP) for the whole library or one machine. Nothing is sent anywhere. --dry-run prints every entry in full and writes nothing

Usage: cubeo-cli support-bundle [OPTIONS] [FILE]

Arguments:
  [FILE]  New file to write. An existing file is never replaced

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --machine <MACHINE>  Include only this machine
      --dry-run            
  -h, --help               Print help
```

## serial-log

```text
Print the last 64 KiB a disk guest wrote to its serial port (Linux x86-64 or a QEMU disk on an Apple silicon Mac, serial set to log or socket). The guest chooses this text. It can contain secrets

Usage: cubeo-cli serial-log [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## serial-socket

```text
Print the private Unix socket of a disk guest's serial port (Linux x86-64 or a QEMU disk on an Apple silicon Mac, serial set to socket). On macOS, a long path also gets a directory and relative path for local tools. One client at a time

Usage: cubeo-cli serial-socket [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## serial-send

```text
Type text on a running disk guest's serial port (serial set to socket) and print the lines it writes back. Connects to the socket, sends, reads for --wait-ms and lets go. Refused while another program holds the socket

Usage: cubeo-cli serial-send [OPTIONS] <ID> <TEXT>

Arguments:
  <ID>    
  <TEXT>  Sent as UTF-8 bytes, at most 4096. Use --enter to end the line

Options:
      --enter              Press Enter after the text: a carriage return, as a serial terminal sends
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --wait-ms <WAIT_MS>  How long to collect the guest's answer, in milliseconds, at most 10000 [default: 1000]
  -h, --help               Print help
```

## activity

```text
Read CPU count, memory, disk I/O counters and device presence for the current boot

Usage: cubeo-cli activity [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## memory

```text
Set the memory target in MiB of a running Linux disk guest started with --balloon true, between a quarter of its memory (256 MiB at least) and all of it. Prints what the guest holds right after; `activity` follows it

Usage: cubeo-cli memory [OPTIONS] <ID> <MIB>

Arguments:
  <ID>   
  <MIB>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## remote-display

```text
Show, set or turn off the remote display of a QEMU disk guest on Linux or an Apple silicon Mac: a VNC listener for other clients. VNC's password is weak (8 characters) and the traffic is not encrypted, so keep 127.0.0.1 and use an SSH tunnel. --port saves the setting and opens nothing. --password-stdin opens it on a running guest with one 8-character line from a pipe, and is needed again after each start: the password is never saved

Usage: cubeo-cli remote-display [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --port <PORT>        Host port from 1024 to 65535
      --address <ADDRESS>  Listen on this IP address instead of 127.0.0.1. Opening it then needs --expose-to-network every time
      --expose-to-network  Accept that other computers can reach the guest's screen and keyboard at the saved address
      --password-stdin     
      --off                Stop listening, disconnect the clients and clear the setting
  -h, --help               Print help
```

## forward

```text
Show or replace local NAT port rules. Repeat --rule tcp:2222:22 to set multiple rules

Usage: cubeo-cli forward [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --rule <RULE>        
      --clear              
  -h, --help               Print help
```

## auto-snapshot

```text
Show or set how many automatic snapshots a disk guest keeps (Linux x86-64, or a QEMU disk on an Apple silicon Mac). One is taken before each start from disk and the oldest automatic ones are deleted. --keep 0 turns them off

Usage: cubeo-cli auto-snapshot [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --keep <KEEP>        
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## share

```text
Show or replace host folders a disk guest may mount on a Linux x86-64 or Apple silicon host. Repeat --folder docs=/host/folder (read-only) or docs:rw=/host/folder. Prints the mount command to run in the guest

Usage: cubeo-cli share [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --folder <FOLDER>    
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --clear              
  -h, --help               Print help
```

## floppy

```text
Show the floppy image kept in a machine's drive A: on this computer, save one or clear it (x86 QEMU disk guests on Linux x86-64 or an Apple silicon Mac). A start from disk boots the floppy first. A guest running with a floppy drive gets the new disk, or an empty drive, at once: use this to swap disks during an installation. Write-protected unless --writable

Usage: cubeo-cli floppy [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --image <IMAGE>      A raw image of a standard floppy size. Only its size is read
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --writable           Let the guest write to the image file
      --clear              
  -h, --help               Print help
```

## device

```text
Connect or disconnect the virtual cable, or request optical ejection

Usage: cubeo-cli device [OPTIONS] <ID> <ACTION>

Arguments:
  <ID>      
  <ACTION>  [possible values: connect, disconnect, eject]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## network-delay

```text
Change the packet delay of a running Linux disk guest now, for this session only: packets are held and released together every MS milliseconds, 0 (off) to 1000. Save it with edit --network-delay-ms

Usage: cubeo-cli network-delay [OPTIONS] <ID> <MS>

Arguments:
  <ID>  
  <MS>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## power

```text
Send a power command to a disk guest. Off and reset require --confirm

Usage: cubeo-cli power [OPTIONS] <ID> <ACTION>

Arguments:
  <ID>      
  <ACTION>  [possible values: pause, resume, shutdown, reset, off]

Options:
      --confirm            
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## suspend

```text
Suspend a running QEMU disk guest to disk: save its memory and devices in its folder and stop it. `start UUID` resumes it where it was. --discard deletes the saved state of a suspended guest instead, which then starts from its disk as after a power cut. Not for Apple or Hyper-V disks

Usage: cubeo-cli suspend [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --discard            
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## clone

```text
Make an independent, powered-off copy of a disk guest without snapshot history

Usage: cubeo-cli clone [OPTIONS] <ID> <NAME>

Arguments:
  <ID>    
  <NAME>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## export-disk

```text
Export a stopped QEMU disk as VDI, VHD or VMDK, selected by the filename extension. The result lists what the file holds and what it leaves out

Usage: cubeo-cli export-disk [OPTIONS] <ID> <DESTINATION>

Arguments:
  <ID>           
  <DESTINATION>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --without-tpm        Export a machine that has a TPM without the TPM's state, which is never exported. The guest loses what it sealed to the TPM: for Windows, BitLocker keys and Windows Hello
  -h, --help               Print help
```

## export-appliance

```text
Export a powered-off BIOS or UEFI machine, x86, x86-64 or Arm64, as OVA or loose OVF, without snapshots, network configuration or the UEFI variables file. The result lists what is left out

Usage: cubeo-cli export-appliance [OPTIONS] <ID> <DESTINATION>

Arguments:
  <ID>           
  <DESTINATION>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --loose-ovf          Write appliance.ovf and disk.vmdk into a new destination directory
      --without-tpm        Export a machine that has a TPM without the TPM's state, which is never exported. The copy arrives with the TPM off and loses what the guest sealed to it: for Windows, BitLocker keys and Windows Hello
  -h, --help               Print help
```

## export-archive

```text
Export a powered-off QEMU machine as a portable native .boxcraft archive carrying its system and data disks, offline snapshot DAG, and sanitized portable hardware settings. TPM secrets and host-local settings are never exported

Usage: cubeo-cli export-archive [OPTIONS] <ID> <DESTINATION>

Arguments:
  <ID>           
  <DESTINATION>  

Options:
      --include-uefi-vars  Include UEFI variable stores (`vars.fd` and per-snapshot saved variables) for a UEFI machine
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --without-tpm        Export a machine that has a TPM without its TPM state, which is never exported
  -h, --help               Print help
```

## send-key

```text
Press one guest key, such as enter, up, esc or f12, alone or with ctrl, alt, shift or super held: shift+f10, ctrl+c, alt+f4, ctrl+alt+f3, super. A key is a name, a lowercase letter, a digit or an unshifted US-keyboard symbol. Ctrl+alt+delete requires --confirm

Usage: cubeo-cli send-key [OPTIONS] <ID> <KEY>

Arguments:
  <ID>   
  <KEY>  

Options:
      --confirm            
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## usb-attach

```text
Plug a host USB device, an id from `devices`, into a running disk guest. Keyboards, storage and hubs are refused, and your account needs read and write access to the device

Usage: cubeo-cli usb-attach [OPTIONS] <ID> <DEVICE>

Arguments:
  <ID>      
  <DEVICE>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## usb-detach

```text
Unplug a device that `usb-attach` plugged in

Usage: cubeo-cli usb-detach [OPTIONS] <ID> <DEVICE>

Arguments:
  <ID>      
  <DEVICE>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## type-text

```text
Type text into a running background guest as key presses on a US keyboard: printable ASCII, Tab and line breaks, up to 2,000 characters. A line break presses Enter. Nothing is typed when the text holds any other character

Usage: cubeo-cli type-text [OPTIONS] <ID> <TEXT>

Arguments:
  <ID>    
  <TEXT>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## click

```text
Click a pointer button at a pixel of a running background guest's display, as `capture` shows it

Usage: cubeo-cli click [OPTIONS] <ID> <X> <Y>

Arguments:
  <ID>  
  <X>   
  <Y>   

Options:
      --button <BUTTON>    left, middle or right [default: left]
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --count <COUNT>      Presses in quick succession: 2 is a double click [default: 1]
  -h, --help               Print help
```

## drag

```text
Press the left pointer button at one pixel of a running background guest's display, move to another and release there

Usage: cubeo-cli drag [OPTIONS] <ID> <FROM_X> <FROM_Y> <TO_X> <TO_Y>

Arguments:
  <ID>      
  <FROM_X>  
  <FROM_Y>  
  <TO_X>    
  <TO_Y>    

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## scroll

```text
Turn the pointer wheel over a pixel of a running background guest's display: NOTCHES down when positive, up when negative, at most 30

Usage: cubeo-cli scroll [OPTIONS] <ID> <X> <Y> <NOTCHES>

Arguments:
  <ID>       
  <X>        
  <Y>        
  <NOTCHES>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## capture

```text
Save a guest-only PNG without interrupting the desktop console

Usage: cubeo-cli capture [OPTIONS] <ID> <FILE>

Arguments:
  <ID>    
  <FILE>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## wait-display

```text
Wait until a running guest's display changes, or until it has stopped changing, and say which happened. `reached` is false when the timeout passed first

Usage: cubeo-cli wait-display [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>      Inventory file. Defaults to the per-user Cubeo data directory
      --until <UNTIL>          change: the display differs from how it looked at the start. settle: it stayed the same for --quiet-ms [default: settle]
      --timeout <TIMEOUT>      Seconds to wait at most, up to 120 [default: 30]
      --quiet-ms <QUIET_MS>    For settle: how long the display must stay the same, in milliseconds, up to 30000 [default: 2000]
      --threshold <THRESHOLD>  Pixels that must differ for two frames to count as different. By default a thousandth of the display, which a blinking text cursor stays under. 1 counts any pixel
  -h, --help                   Print help
```

## capture-traffic

```text
Record a running disk guest's network traffic as a pcap file for tcpdump or Wireshark (Linux x86-64). Files go to the captures folder inside the machine's private folder and stop at 256 MiB. They hold everything the guest sent and received, including passwords and personal data sent without encryption. Keep them private. Delete takes the file name that list prints. Each finished capture is listed with its frame count, first and last frame time, bytes and most common protocols, or the reason it has none

Usage: cubeo-cli capture-traffic [OPTIONS] <ID> <ACTION> [NAME]

Arguments:
  <ID>      
  <ACTION>  [possible values: start, stop, list, delete]
  [NAME]    

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## send-file

```text
Copy one host file of up to 64 MiB to a new path in a running disk guest. The guest must run qemu-guest-agent

Usage: cubeo-cli send-file [OPTIONS] <ID> <FILE> <GUEST_PATH>

Arguments:
  <ID>          
  <FILE>        
  <GUEST_PATH>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## send-dir

```text
Copy one host directory (up to 64 MiB, 256 files, depth 16, rejecting all symbolic links) into a POSIX directory inside a running disk guest through qemu-guest-agent

Usage: cubeo-cli send-dir [OPTIONS] <ID> <DIRECTORY> <GUEST_PATH>

Arguments:
  <ID>          
  <DIRECTORY>   
  <GUEST_PATH>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## fetch-file

```text
Copy one guest file of up to 64 MiB from a running disk guest to a new host path. The guest must run qemu-guest-agent

Usage: cubeo-cli fetch-file [OPTIONS] <ID> <GUEST_PATH> <FILE>

Arguments:
  <ID>          
  <GUEST_PATH>  
  <FILE>        

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## fetch-dir

```text
Copy one POSIX guest directory (up to 64 MiB, 256 files, depth 16, rejecting symbolic links) from a running disk guest to a new host directory through qemu-guest-agent

Usage: cubeo-cli fetch-dir [OPTIONS] <ID> <GUEST_PATH> <DIRECTORY>

Arguments:
  <ID>          
  <GUEST_PATH>  
  <DIRECTORY>   

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## guest-info

```text
Ask qemu-guest-agent in a running disk guest for its OS, hostname and IP addresses. Fails within a few seconds when no agent answers

Usage: cubeo-cli guest-info [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## guest-exec

```text
Run one command in a running disk guest through qemu-guest-agent and print its exit code and up to 1 MiB of each output stream. Waits up to 60 seconds. Put the command after `--`

Usage: cubeo-cli guest-exec [OPTIONS] <ID> -- <COMMAND>...

Arguments:
  <ID>          
  <COMMAND>...  

Options:
      --as-agent-user      Acknowledge that the command runs as the guest agent's user, usually root
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## snapshot

```text
Work with QEMU disk snapshots (covering the system disk, attached data disks, UEFI variables and portable hardware settings while powered off), or on Windows full copies of a powered-off Hyper-V disk. On a running single-disk Linux BIOS guest they include memory. Restore and delete require --confirm. Rename takes --to. Describe takes --description. Both need a powered-off guest

Usage: cubeo-cli snapshot [OPTIONS] <ID> <ACTION> [NAME]

Arguments:
  <ID>      
  <ACTION>  [possible values: list, create, restore, delete, rename, describe]
  [NAME]    

Options:
      --library <LIBRARY>          Inventory file. Defaults to the per-user Cubeo data directory
      --to <TO>                    New name for rename
      --description <DESCRIPTION>  Snapshot description for describe. An empty string removes it
      --confirm                    
  -h, --help                       Print help
```

## network

```text
Manage library-defined named virtual networks (NAT, Isolated or Internal segments)

Usage: cubeo-cli network [OPTIONS] <COMMAND>

Commands:
  list    List all named virtual networks and the machines attached to each
  create  Create a named virtual network with its own mode, subnet, DHCP start and DNS domain
  edit    Edit or rename a named virtual network while no attached guest is running
  start   Start a stopped virtual network so attached machines can boot on it
  stop    Stop a virtual network while no attached machine is running
  delete  Delete a virtual network that no machine references
  help    Print this message or the help of the given subcommand(s)

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## bridges

```text
List what a Bridged disk guest can join here: host bridges and tap devices this account owns on Linux, Hyper-V virtual switches on Windows. Each one that cannot be used says why and what an administrator would change. Reads only: Cubeo never creates a bridge, tap or switch, or edits network configuration

Usage: cubeo-cli bridges [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## devices

```text
List Linux USB and display devices and reasons for blocked assignments

Usage: cubeo-cli devices [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## gpu-readiness

```text
Report what GPU passthrough still needs on this Linux host, with the host steps for each adapter and what is already done, or on Windows which GPUs Hyper-V can partition for a guest. Reads only and changes nothing: you run the steps. Not yet checked on physical GPUs

Usage: cubeo-cli gpu-readiness [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --steps              Print only the steps, as text to read and paste, instead of the JSON report
  -h, --help               Print help
```

## gpu-drivers

```text
Copy this computer's GPU driver into a running Windows guest that has a Hyper-V GPU partition, through the Guest Service Interface, into C:\Windows\System32\HostDriverStore\FileRepository. Restart the guest afterwards. Windows hosts only; nothing runs in the guest and nothing is installed on the host

Usage: cubeo-cli gpu-drivers [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## catalog

```text
List pinned images without contacting the network

Usage: cubeo-cli catalog [OPTIONS]

Options:
      --library <LIBRARY>        Inventory file. Defaults to the per-user Cubeo data directory
      --osinfo                   List HTTPS installer references from the bundled osinfo-db
      --osinfo-dir <OSINFO_DIR>  Browse unverified HTTPS references from an unpacked osinfo-db directory
  -h, --help                     Print help
```

## download

```text
Download or verify catalog media without booting it

Usage: cubeo-cli download [OPTIONS] <ID> <DIRECTORY>

Arguments:
  <ID>         
  <DIRECTORY>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## list

```text
List machine definitions, ungrouped first and then by group, favorites first in each. `created` and `last_started` are seconds since the Unix epoch. `last_started` is local to this computer

Usage: cubeo-cli list [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --sort <SORT>        Order inside a group: added, name or started (most recent first) [default: added]
  -h, --help               Print help
```

## guest-tools

```text
Show the guest packages QEMU features rely on and the install commands for this machine's guest OS

Usage: cubeo-cli guest-tools [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## create

```text
Save a definition without allocating any disks

Usage: cubeo-cli create [OPTIONS] <NAME>

Arguments:
  <NAME>  

Options:
      --iso <ISO>
          Start with the hardware and OS suggested for this installer
      --library <LIBRARY>
          Inventory file. Defaults to the per-user Cubeo data directory
      --macos
          A macOS guest (a Mac with Apple silicon): start with what Apple's latest restore image for this Mac needs. Asks Apple's framework about the image and downloads nothing
      --guest <GUEST>
          Guest OS label, such as Debian, Windows 11 or FreeDOS. A new machine takes it from --iso when the media is recognized, and is labelled Other otherwise
      --cpus <CPUS>
          Virtual CPUs, from 1 to the number of CPUs this computer has
      --sockets <SOCKETS>
          Sockets the virtual CPUs are split across evenly, for QEMU guests on Linux. 1 is the default
      --cpu-model <CPU_MODEL>
          CPU model for QEMU: host (default) or baseline (Nehalem). Under x86-64 emulation, host means QEMU's maximum
      --nested <NESTED>
          true or false. Expose or hide the host's virtualization extension in a QEMU guest on Linux. Unset, host passthrough exposes it when the host kernel allows nesting and baseline does not [possible values: true, false]
      --memory-mib <MEMORY_MIB>
          Memory in MiB, at most what this computer has
      --disk-gib <DISK_GIB>
          
      --architecture <ARCHITECTURE>
          native, x86, x86_64 or aarch64
      --firmware <FIRMWARE>
          auto, bios or uefi
      --display <DISPLAY>
          Display adapter for QEMU guests on Linux: auto, vga, virtio, virgl (VirtIO 3D with OpenGL) or venus (VirtIO 3D with OpenGL and Vulkan). Resize-to-window needs virtio or 3D. 3D needs a Linux host with a GPU and QEMU's 3D modules, has no Windows guest driver and is not yet checked on physical GPUs: see 3d-readiness
      --render-node <RENDER_NODE>
          The host GPU render node a 3D display draws with, such as /dev/dri/renderD129, or auto to let Cubeo pick the boot GPU's when the guest starts
      --monitors <MONITORS>
          1 or 2 guest monitors for a QEMU disk boot on Linux. 2 needs a 64-bit guest on the virtio display adapter
      --network <NETWORK>
          disconnected, nat, host-only (forwarded ports only, no outside access), internal (a segment shared with other internal guests of this library, no host or outside access), bridged (the LAN, through --bridge) or named (a library virtual network chosen with --virtual-network). Host-only and internal are for QEMU disk guests
      --bridge <BRIDGE>
          What a bridged guest joins: a host bridge or a tap device this account owns on Linux, or an External Hyper-V virtual switch on Windows, by name. `bridges` lists them. Pass an empty string to clear it. Not available on a Mac
      --virtual-network <VIRTUAL_NETWORK>
          Name of a library virtual network from `network list` when `--network named` is chosen. Pass an empty string to clear it
      --network-delay-ms <NETWORK_DELAY_MS>
          Hold the adapter's packets and release them together every this many milliseconds, 0 (off) to 1000. Linux disk guests, from the next start. It adds a varying delay and slows transfers; it is not a bandwidth limit
      --serial <SERIAL>
          Guest serial port for a QEMU disk boot on Linux or an Apple silicon Mac: off, log (a capped file) or socket (a private Unix socket)
      --clipboard-to-guest <CLIPBOARD_TO_GUEST>
          true or false. Let the desktop console send host clipboard text to a guest running spice-vdagent, with its Devices command, or by itself when --clipboard-automatic is also true. On a Mac an Apple disk shares the clipboard automatically, and only when both directions are true [possible values: true, false]
      --clipboard-to-host <CLIPBOARD_TO_HOST>
          true or false. Let the desktop console copy clipboard text from a guest running spice-vdagent, with its Devices command, or by itself when --clipboard-automatic is also true [possible values: true, false]
      --clipboard-automatic <CLIPBOARD_AUTOMATIC>
          true or false. Keep the host and guest clipboards in step automatically while the desktop console is shown, in each direction allowed. Off by default, including for machines saved before it existed; without it, text moves only with the console's Devices commands. It needs a direction allowed and is not kept on its own. An Apple disk on a Mac already shares automatically when both directions are true, so this changes nothing there [possible values: true, false]
      --tpm <TPM>
          true or false. Give a disk guest on a Linux host a TPM 2.0 device. Needs swtpm on PATH. Snapshots and exports are refused while it is on [possible values: true, false]
      --secure-boot <SECURE_BOOT>
          off, capable or enforcing. Secure Boot firmware for a UEFI disk guest on a Linux host. capable enrolls no keys and checks no signatures. enforcing starts from the host's variables file with keys enrolled. To change it on a machine with a disk, use edit with --replace-variables
      --sound <SOUND>
          true or false. Give a Linux disk guest a sound card through PulseAudio or PipeWire. Playback-only unless `--microphone true` is also set [possible values: true, false]
      --microphone <MICROPHONE>
          true or false. Share this computer's microphone with a Linux disk guest (needs `--sound true`). Off by default; turn it off and restart the guest to take it back [possible values: true, false]
      --balloon <BALLOON>
          true or false. Give a Linux disk guest a virtio memory balloon, so `memory` can lower its memory while it runs. A guest without the virtio balloon driver ignores it [possible values: true, false]
      --overcommit <OVERCOMMIT>
          true or false. Start a disk guest on Linux or a Mac even when the host has less memory available than the guest is given [possible values: true, false]
      --autostart <AUTOSTART>
          true or false. Start this Linux disk guest in the background when the Cubeo desktop opens or `cubeo-cli autostart` runs. Nothing starts before login [possible values: true, false]
      --clock <CLOCK>
          Hardware clock of a QEMU disk guest on Linux: utc (the default) or local (host local time, which Windows expects)
      --keep-running-on-close <KEEP_RUNNING_ON_CLOSE>
          true or false. Closing the desktop window leaves this Linux disk guest running without asking [possible values: true, false]
      --guest-reset <GUEST_RESET>
          On a QEMU disk guest reset: restart (default) or power-off. Does not change installer restarts
      --boot-menu <BOOT_MENU>
          Firmware boot menu on QEMU PC disk boots: default, show or hide. The boot order stays the same
      --network-card <NETWORK_CARD>
          Network card of a QEMU disk guest on Linux: e1000 (the default) or pcnet (AMD PCnet, for DOS and other systems with no e1000 driver)
      --disk-controller <DISK_CONTROLLER>
          Where a 64-bit x86 QEMU disk guest finds its disks: sata (the default), ide (the legacy PC that 32-bit guests always get, with room for 1 data disk), virtio (VirtIO block) or nvme. VirtIO and NVMe put the disk on PCI slot 5 and data disks on 6 to 8, need the guest's driver for them and keep the CD on SATA. Arm64 guests have VirtIO block, or NVMe for Windows, whatever is saved
      --rng <RNG>
          true or false. Give a QEMU disk guest a VirtIO random number generator fed from the host's /dev/urandom, at PCI slot 4. On for a new machine; a machine saved before it existed has it off. A guest without the driver ignores it [possible values: true, false]
      --guest-agent <GUEST_AGENT>
          true or false. Give a Linux disk guest the QEMU guest agent channel. Unset, every guest has it except those labelled DOS, OS/2, ReactOS or a Windows before 10, which would ask for a driver for it [possible values: true, false]
      --gpu-partition <GPU_PARTITION>
          true or false. Give a Windows 10 or 11 disk guest on a Windows host a partition of this computer's GPU through Hyper-V GPU partitioning, from the next start. Run `gpu-readiness` first. Microsoft supports it only on Windows Server 2025 with listed GPUs. Linux guests are refused [possible values: true, false]
      --notes <NOTES>
          Free-text description of up to 2000 characters. Pass an empty string to clear it
      --group <GROUP>
          Group heading the machine is listed under. Pass an empty string for none. The disk is not touched
      --favorite <FAVORITE>
          true or false. Favorites are listed first in their group [possible values: true, false]
  -h, --help
          Print help
```

## edit

```text
Change only the supplied fields of a definition

Usage: cubeo-cli edit [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>
          Inventory file. Defaults to the per-user Cubeo data directory
      --name <NAME>
          
      --replace-variables
          Confirm that a --secure-boot change on a machine with a disk replaces its UEFI variables file, which loses the boot entries, boot order and keys saved in it
      --guest <GUEST>
          Guest OS label, such as Debian, Windows 11 or FreeDOS. A new machine takes it from --iso when the media is recognized, and is labelled Other otherwise
      --cpus <CPUS>
          Virtual CPUs, from 1 to the number of CPUs this computer has
      --sockets <SOCKETS>
          Sockets the virtual CPUs are split across evenly, for QEMU guests on Linux. 1 is the default
      --cpu-model <CPU_MODEL>
          CPU model for QEMU: host (default) or baseline (Nehalem). Under x86-64 emulation, host means QEMU's maximum
      --nested <NESTED>
          true or false. Expose or hide the host's virtualization extension in a QEMU guest on Linux. Unset, host passthrough exposes it when the host kernel allows nesting and baseline does not [possible values: true, false]
      --memory-mib <MEMORY_MIB>
          Memory in MiB, at most what this computer has
      --disk-gib <DISK_GIB>
          
      --architecture <ARCHITECTURE>
          native, x86, x86_64 or aarch64
      --firmware <FIRMWARE>
          auto, bios or uefi
      --display <DISPLAY>
          Display adapter for QEMU guests on Linux: auto, vga, virtio, virgl (VirtIO 3D with OpenGL) or venus (VirtIO 3D with OpenGL and Vulkan). Resize-to-window needs virtio or 3D. 3D needs a Linux host with a GPU and QEMU's 3D modules, has no Windows guest driver and is not yet checked on physical GPUs: see 3d-readiness
      --render-node <RENDER_NODE>
          The host GPU render node a 3D display draws with, such as /dev/dri/renderD129, or auto to let Cubeo pick the boot GPU's when the guest starts
      --monitors <MONITORS>
          1 or 2 guest monitors for a QEMU disk boot on Linux. 2 needs a 64-bit guest on the virtio display adapter
      --network <NETWORK>
          disconnected, nat, host-only (forwarded ports only, no outside access), internal (a segment shared with other internal guests of this library, no host or outside access), bridged (the LAN, through --bridge) or named (a library virtual network chosen with --virtual-network). Host-only and internal are for QEMU disk guests
      --bridge <BRIDGE>
          What a bridged guest joins: a host bridge or a tap device this account owns on Linux, or an External Hyper-V virtual switch on Windows, by name. `bridges` lists them. Pass an empty string to clear it. Not available on a Mac
      --virtual-network <VIRTUAL_NETWORK>
          Name of a library virtual network from `network list` when `--network named` is chosen. Pass an empty string to clear it
      --network-delay-ms <NETWORK_DELAY_MS>
          Hold the adapter's packets and release them together every this many milliseconds, 0 (off) to 1000. Linux disk guests, from the next start. It adds a varying delay and slows transfers; it is not a bandwidth limit
      --serial <SERIAL>
          Guest serial port for a QEMU disk boot on Linux or an Apple silicon Mac: off, log (a capped file) or socket (a private Unix socket)
      --clipboard-to-guest <CLIPBOARD_TO_GUEST>
          true or false. Let the desktop console send host clipboard text to a guest running spice-vdagent, with its Devices command, or by itself when --clipboard-automatic is also true. On a Mac an Apple disk shares the clipboard automatically, and only when both directions are true [possible values: true, false]
      --clipboard-to-host <CLIPBOARD_TO_HOST>
          true or false. Let the desktop console copy clipboard text from a guest running spice-vdagent, with its Devices command, or by itself when --clipboard-automatic is also true [possible values: true, false]
      --clipboard-automatic <CLIPBOARD_AUTOMATIC>
          true or false. Keep the host and guest clipboards in step automatically while the desktop console is shown, in each direction allowed. Off by default, including for machines saved before it existed; without it, text moves only with the console's Devices commands. It needs a direction allowed and is not kept on its own. An Apple disk on a Mac already shares automatically when both directions are true, so this changes nothing there [possible values: true, false]
      --tpm <TPM>
          true or false. Give a disk guest on a Linux host a TPM 2.0 device. Needs swtpm on PATH. Snapshots and exports are refused while it is on [possible values: true, false]
      --secure-boot <SECURE_BOOT>
          off, capable or enforcing. Secure Boot firmware for a UEFI disk guest on a Linux host. capable enrolls no keys and checks no signatures. enforcing starts from the host's variables file with keys enrolled. To change it on a machine with a disk, use edit with --replace-variables
      --sound <SOUND>
          true or false. Give a Linux disk guest a sound card through PulseAudio or PipeWire. Playback-only unless `--microphone true` is also set [possible values: true, false]
      --microphone <MICROPHONE>
          true or false. Share this computer's microphone with a Linux disk guest (needs `--sound true`). Off by default; turn it off and restart the guest to take it back [possible values: true, false]
      --balloon <BALLOON>
          true or false. Give a Linux disk guest a virtio memory balloon, so `memory` can lower its memory while it runs. A guest without the virtio balloon driver ignores it [possible values: true, false]
      --overcommit <OVERCOMMIT>
          true or false. Start a disk guest on Linux or a Mac even when the host has less memory available than the guest is given [possible values: true, false]
      --autostart <AUTOSTART>
          true or false. Start this Linux disk guest in the background when the Cubeo desktop opens or `cubeo-cli autostart` runs. Nothing starts before login [possible values: true, false]
      --clock <CLOCK>
          Hardware clock of a QEMU disk guest on Linux: utc (the default) or local (host local time, which Windows expects)
      --keep-running-on-close <KEEP_RUNNING_ON_CLOSE>
          true or false. Closing the desktop window leaves this Linux disk guest running without asking [possible values: true, false]
      --guest-reset <GUEST_RESET>
          On a QEMU disk guest reset: restart (default) or power-off. Does not change installer restarts
      --boot-menu <BOOT_MENU>
          Firmware boot menu on QEMU PC disk boots: default, show or hide. The boot order stays the same
      --network-card <NETWORK_CARD>
          Network card of a QEMU disk guest on Linux: e1000 (the default) or pcnet (AMD PCnet, for DOS and other systems with no e1000 driver)
      --disk-controller <DISK_CONTROLLER>
          Where a 64-bit x86 QEMU disk guest finds its disks: sata (the default), ide (the legacy PC that 32-bit guests always get, with room for 1 data disk), virtio (VirtIO block) or nvme. VirtIO and NVMe put the disk on PCI slot 5 and data disks on 6 to 8, need the guest's driver for them and keep the CD on SATA. Arm64 guests have VirtIO block, or NVMe for Windows, whatever is saved
      --rng <RNG>
          true or false. Give a QEMU disk guest a VirtIO random number generator fed from the host's /dev/urandom, at PCI slot 4. On for a new machine; a machine saved before it existed has it off. A guest without the driver ignores it [possible values: true, false]
      --guest-agent <GUEST_AGENT>
          true or false. Give a Linux disk guest the QEMU guest agent channel. Unset, every guest has it except those labelled DOS, OS/2, ReactOS or a Windows before 10, which would ask for a driver for it [possible values: true, false]
      --gpu-partition <GPU_PARTITION>
          true or false. Give a Windows 10 or 11 disk guest on a Windows host a partition of this computer's GPU through Hyper-V GPU partitioning, from the next start. Run `gpu-readiness` first. Microsoft supports it only on Windows Server 2025 with listed GPUs. Linux guests are refused [possible values: true, false]
      --notes <NOTES>
          Free-text description of up to 2000 characters. Pass an empty string to clear it
      --group <GROUP>
          Group heading the machine is listed under. Pass an empty string for none. The disk is not touched
      --favorite <FAVORITE>
          true or false. Favorites are listed first in their group [possible values: true, false]
  -h, --help
          Print help
```

## config

```text
Print one machine's definition as JSON. Replace its settings from a file, explain each setting in plain words, or preview the QEMU arguments

Usage: cubeo-cli config [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --set <SET>          Validate this JSON file and save it. The ID, disk entry, creation time and shared folders must stay as printed
      --qemu               Preview the QEMU arguments for a start from a QEMU disk (Linux x86-64, an Apple silicon Mac or Windows x64). Nothing is launched
      --explain            List every setting with its label, value, a short explanation and where to change it, as the desktop's Configuration page shows them. `here` says what this computer does with the setting for this machine: used, replaced (with `gets`, what the guest has instead), refused (the machine does not start from its disk while it is on) or unused
  -h, --help               Print help
```

## remove

```text
Forget a definition by UUID. Without --delete-files the machine's folder and disk stay on this computer: the result says where and how large. --delete-files --confirm also deletes that folder for good, with the disk of any engine, its snapshots, firmware variables, TPM state, saved state and logs, and reports `bytes_freed`. It cannot be undone, and is refused while the machine runs or its folder holds a file Cubeo did not put there

Usage: cubeo-cli remove [OPTIONS] <ID>

Arguments:
  <ID>  

Options:
      --delete-files       
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --trash-disk         Deprecated: the same as --delete-files. Nothing moves to the old Trash folder any more
      --confirm            
  -h, --help               Print help
```

## media

```text
List every disk and disc this library keeps or points at: its kind, path, capacity, host space, format, the machines that use it and why it can or cannot be deleted. `media remove` and `media empty-trash` delete for good, only what no machine uses and only inside the library's own folders

Usage: cubeo-cli media [OPTIONS] [COMMAND]

Commands:
  remove       Delete one file from the library's Media folder for good, by its file name there. Refused for a link and while a machine uses the file. Requires --confirm
  empty-trash  Delete the disk of one removed machine from the old Trash folder for good, or every disk in Trash without an ID. Nothing moves to Trash any more: this empties what an earlier version moved there. Requires --confirm
  help         Print this message or the help of the given subcommand(s)

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## kept-disks

```text
List the machine folders of this library that no definition points to, as `remove` leaves them, with the space each takes on this computer and the name, guest, CPUs and memory of the definition `remove` saved there. Reads only. --delete UUID --confirm deletes one folder for good, whole, with the disk of any engine, and reports `bytes_freed`; it also finishes a deletion that stopped (`partly_deleted`). --restore UUID makes one a powered-off machine again in place, disconnected from the network; nothing is copied. --name renames it, and a folder kept before definitions were saved needs one

Usage: cubeo-cli kept-disks [OPTIONS]

Options:
      --delete <DELETE>    
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
      --trash <TRASH>      Deprecated: the same as --delete. Nothing moves to the old Trash folder any more
      --confirm            
      --restore <RESTORE>  
      --name <NAME>        
  -h, --help               Print help
```

## remote

```text
Use an SSH-configured host instead of this computer: a Cubeo provider, or a node that answers pvesh (compatible with Proxmox VE; untested against a real node)

Usage: cubeo-cli remote [OPTIONS] <DESTINATION> <COMMAND>

Commands:
  host    Inspect the host: its kind, platform and supported remote operations
  list    List the machines stored on the host
  status  Read the state of one machine
  start   Start a machine. A provider needs its server's approval, a pvesh node needs --allow-power
  power   Send power control. Off and reset require --confirm
  help    Print this message or the help of the given subcommand(s)

Arguments:
  <DESTINATION>  

Options:
      --library <LIBRARY>        Inventory file. Defaults to the per-user Cubeo data directory
      --ssh-config <SSH_CONFIG>  Use this OpenSSH configuration in place of the default
      --allow-power              Allow start and power requests to a pvesh node. A Cubeo provider is allowed on its server
      --diagnostics              After an error, also print what SSH and the remote shell reported
  -h, --help                     Print help
```

## preferences

```text
Print the application preferences as JSON, with the file they are saved in. They are per user, not part of a library: what a new machine starts with, which library opens without --library, and how the desktop checks for updates, closes and asks. `set` and `reset` change them, checked as the desktop checks

Usage: cubeo-cli preferences [OPTIONS] [COMMAND]

Commands:
  set    Set one preference, such as `set new_machines.network disconnected` or `set updates.check_at_start true`
  reset  Put one preference (`new_machines.cpus`), one section (`new_machines`) or, with no key, all of them back to the default
  help   Print this message or the help of the given subcommand(s)

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## rpc

```text
Serve read-only, line-delimited JSON-RPC on stdin and stdout

Usage: cubeo-cli rpc [OPTIONS]

Options:
      --library <LIBRARY>  Inventory file. Defaults to the per-user Cubeo data directory
  -h, --help               Print help
```

## rest

```text
Serve the local REST API on 127.0.0.1 until stopped. Read-only by default, no TLS. Every request needs the bearer token from the token file

Usage: cubeo-cli rest [OPTIONS] --port <PORT> --token-file <TOKEN_FILE>

Options:
      --library <LIBRARY>        Inventory file. Defaults to the per-user Cubeo data directory
      --port <PORT>              TCP port on 127.0.0.1. 0 picks a free one. The address is printed on start
      --token-file <TOKEN_FILE>  File holding the bearer token. A missing file is created with a new random token. An existing one must be readable only by you
      --machine <MACHINE>        Restrict inventory and operations to one existing machine UUID
      --allow-write              Allow starting a machine from its disk and power actions
  -h, --help                     Print help
```
