#!/usr/bin/env python3
"""Write docs/CLI.md from the help that cubeo-cli prints, so the page never drifts from the program."""
import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def cli_help(*words):
    env = {**os.environ, "COLUMNS": "100"}
    return subprocess.run(["cargo", "run", "--quiet", "--locked", "-p", "cubeo-cli", "--", *words, "--help"], cwd=ROOT,
                          env=env, capture_output=True, text=True, check=True).stdout.rstrip()


def main():
    top = cli_help()
    commands = re.findall(r"^  ([a-z][a-z0-9-]*) ", top.split("Commands:")[1].split("\nOptions:")[0], re.M)
    pages = [
        "# Command line",
        "`cubeo-cli` does what the window does, on the same library. This page is written by "
        "`scripts/cli-doc.py` from the program's own help.",
        "```bash\ncubeo-cli list\ncubeo-cli create Debian --iso debian.iso --cpus 2 --memory-mib 4096 "
        "--disk-gib 32\ncubeo-cli status UUID\n```",
        f"## All commands\n\n```text\n{top}\n```",
    ]
    pages += [f"## {name}\n\n```text\n{cli_help(name)}\n```" for name in commands if name != "help"]
    (ROOT / "docs" / "CLI.md").write_text("\n\n".join(pages) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
