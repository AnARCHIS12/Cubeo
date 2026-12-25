#!/usr/bin/env bash
# Nightly checks that need no compiler or network: synthetic archive and launcher suites, the Arch
# handoff launcher test and `bash -n` over the packaging scripts.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/.." && pwd)"
cd "$ROOT"

python3 packaging/nightly-tests.py
bash packaging/linux/nightly-arch-tar-test.sh

for script in \
  packaging/nightly-common.sh \
  packaging/linux/package.sh \
  packaging/linux/flatpak-bundle.sh \
  packaging/linux/flatpak-oci.sh \
  packaging/linux/nightly.sh \
  packaging/linux/nightly-launch.sh \
  packaging/linux/nightly-arch-launch.sh \
  packaging/linux/nightly-arch-tar.sh; do
  bash -n "$script"
done

echo "Nightly checks passed"
