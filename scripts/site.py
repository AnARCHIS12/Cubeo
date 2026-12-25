#!/usr/bin/env python3
"""Build the static website into target/site from the documentation and the published releases.

Needs pandoc, and `gh` for the list of releases (or --releases FILE with the same JSON).
The pages load nothing from another server.
"""
import argparse
import hashlib
import html
import json
import re
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target" / "site"
REPO = "AnARCHIS12/Cubeo"
BLOB = f"https://github.com/{REPO}/blob/main/"
DOCS = [
    ("GUIDED-SETUP", "Guided setup"), ("CONSOLE", "Console and clipboard"), ("GUESTS", "Guest systems"),
    ("CLI", "Command line"), ("CATALOG", "Image catalog"), ("STORAGE", "Disks and storage"), ("GPU", "Graphics"),
    ("HOSTS", "Supported hosts"), ("REMOTE", "Remote hosts"), ("REST", "REST API"), ("MCP", "MCP server"),
    ("FEATURES", "Feature status"), ("BUNDLED-SOFTWARE", "Bundled software"),
]
LANGS = ["en", "fr", "es", "eo"]
# Pictures that still show the earlier interface: left out until they are taken again with a running guest.
STALE = {"guided-setup.png", "guided-install.png", "paused.png", "guest-info.png", "traffic-capture.png",
         "traffic-captures.png", "ubuntu-setup.png", "windows-setup.png", "snapshot-tree.png"}
# GitHub's mark, from Octicons (MIT): see ATTRIBUTION.md.
GITHUB_MARK = (
    '<svg width="22" height="22" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M8 0C3.58 0 0 '
    "3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-"
    ".48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1"
    ".78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27"
    ".68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 "
    '3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>'
)
STARS = 0
# English, French, Spanish, Esperanto.
WORDS = {
    "home": ("Home", "Accueil", "Inicio", "Hejmo"),
    "download": ("Download", "Télécharger", "Descargar", "Elŝuti"),
    "docs": ("Documentation", "Documentation", "Documentación", "Dokumentado"),
    "source": ("Source code", "Code source", "Código fuente", "Fontkodo"),
    "title": ("Virtual machines, without the fuss", "Des machines virtuelles, simplement",
              "Máquinas virtuales, sin complicaciones", "Virtualaj maŝinoj, sen komplikaĵoj"),
    "intro": ("Cubeo creates and runs virtual machines. It is free software for Linux and FreeBSD, forked from BoxCraft.",
              "Cubeo crée et lance des machines virtuelles. C'est un logiciel libre pour Linux et FreeBSD, dérivé de BoxCraft.",
              "Cubeo crea y ejecuta máquinas virtuales. Es software libre para Linux y FreeBSD, derivado de BoxCraft.",
              "Cubeo kreas kaj lanĉas virtualajn maŝinojn. Ĝi estas libera programaro por Linukso kaj FreeBSD, forko de BoxCraft."),
    "get": ("Download Cubeo", "Télécharger Cubeo", "Descargar Cubeo", "Elŝuti Cubeon"),
    "what": ("What it does", "Ce qu'il fait", "Qué hace", "Kion ĝi faras"),
    "create": ("Create a machine", "Créer une machine", "Crear una máquina", "Krei maŝinon"),
    "create2": ("From an ISO file or a guided install.", "Depuis un fichier ISO ou une installation guidée.",
                "Desde un archivo ISO o una instalación guiada.", "El ISO-dosiero aŭ per gvidata instalado."),
    "import": ("Import", "Importer", "Importar", "Importi"),
    "import2": ("VirtualBox, VMware, OVA and disk images.", "VirtualBox, VMware, OVA et images disque.",
                "VirtualBox, VMware, OVA e imágenes de disco.", "VirtualBox, VMware, OVA kaj diskaj bildoj."),
    "snap": ("Snapshots", "Instantanés", "Instantáneas", "Momentfotoj"),
    "snap2": ("Save a state and come back to it.", "Enregistrer un état et y revenir.",
              "Guardar un estado y volver a él.", "Konservi staton kaj reveni al ĝi."),
    "cli": ("Command line", "Ligne de commande", "Línea de órdenes", "Komandlinio"),
    "cli2": ("cubeo-cli does the same without a window.", "cubeo-cli fait la même chose sans fenêtre.",
             "cubeo-cli hace lo mismo sin ventana.", "cubeo-cli faras la samon sen fenestro."),
    "latest": ("Latest version", "Dernière version", "Última versión", "Plej nova versio"),
    "older": ("All versions", "Toutes les versions", "Todas las versiones", "Ĉiuj versioj"),
    "file": ("File", "Fichier", "Archivo", "Dosiero"),
    "size": ("Size", "Taille", "Tamaño", "Grandeco"),
    "notes": ("Changes", "Changements", "Cambios", "Ŝanĝoj"),
    "need": ("Requirements", "Prérequis", "Requisitos", "Antaŭkondiĉoj"),
    "for": ("To", "Pour", "Para", "Por"),
    "required": ("You need", "Il faut", "Hace falta", "Necesas"),
    "install": ("Install a package", "Installer un paquet", "Instalar un paquete", "Instali pakaĵon"),
    "install2": ("A recent x86-64 Linux (glibc 2.35 or newer) and access to /dev/kvm, with virtualization enabled in the firmware settings.",
                 "Un Linux x86-64 récent (glibc 2.35 ou plus) et un accès à /dev/kvm, avec la virtualisation activée dans le BIOS.",
                 "Un Linux x86-64 reciente (glibc 2.35 o superior) y acceso a /dev/kvm, con la virtualización activada en la BIOS.",
                 "Freŝa x86-64-Linukso (glibc 2.35 aŭ pli nova) kaj aliro al /dev/kvm, kun virtualigo ŝaltita en la BIOS."),
    "libs": ("System libraries", "Bibliothèques système", "Bibliotecas del sistema", "Sistemaj bibliotekoj"),
    "libs2": ("libxkbcommon, and Vulkan or EGL. The deb and rpm packages ask for them by themselves.",
              "libxkbcommon, et Vulkan ou EGL. Les paquets deb et rpm les demandent eux-mêmes.",
              "libxkbcommon, y Vulkan o EGL. Los paquetes deb y rpm los piden ellos mismos.",
              "libxkbcommon, kaj Vulkan aŭ EGL. La pakaĵoj deb kaj rpm mem petas ilin."),
    "bundled": ("Already inside the packages", "Déjà inclus dans les paquets", "Ya incluido en los paquetes",
                "Jam en la pakaĵoj"),
    "bundled2": ("QEMU, its firmware and swtpm (the TPM chip that Windows 11 asks for).",
                 "QEMU, ses micrologiciels et swtpm (la puce TPM que demande Windows 11).",
                 "QEMU, su firmware y swtpm (el chip TPM que pide Windows 11).",
                 "QEMU, ĝia mikroprogramaro kaj swtpm (la TPM-ico, kiun Windows 11 postulas)."),
    "optional": ("Optional", "En option", "Opcional", "Laŭvole"),
    "optional2": ("libpulse for sound, libusb for USB devices, virtiofsd and xorriso.",
                  "libpulse pour le son, libusb pour les périphériques USB, virtiofsd et xorriso.",
                  "libpulse para el sonido, libusb para los dispositivos USB, virtiofsd y xorriso.",
                  "libpulse por sono, libusb por USB-aparatoj, virtiofsd kaj xorriso."),
    "build": ("Build it yourself", "Compiler soi-même", "Compilarlo", "Kompili mem"),
    "build2": ("Rust 1.95 or newer, Git and QEMU.", "Rust 1.95 ou plus, Git et QEMU.",
               "Rust 1.95 o superior, Git y QEMU.", "Rust 1.95 aŭ pli nova, Git kaj QEMU."),
    "machine": ("", "Traduction automatique : en cas de doute, la version anglaise fait foi.",
                "Traducción automática: en caso de duda, vale la versión inglesa.",
                "Aŭtomata traduko: en kazo de dubo validas la angla versio."),
    "english": ("The documentation is in English.", "La documentation est en anglais.",
                "La documentación está en inglés.", "La dokumentado estas en la angla."),
    "license": ("MIT or Apache-2.0 licence. Nothing on this site comes from another server.",
                "Licence MIT ou Apache-2.0. Rien sur ce site ne vient d'un autre serveur.",
                "Licencia MIT o Apache-2.0. Nada en este sitio viene de otro servidor.",
                "Permesilo MIT aŭ Apache-2.0. Nenio en ĉi tiu retejo venas de alia servilo."),
}

DOC_LABELS = {
    "GUIDED-SETUP": ("Installation guidée", "Instalación guiada", "Gvidata instalado"),
    "CONSOLE": ("Console et presse-papiers", "Consola y portapapeles", "Konzolo kaj tondujo"),
    "GUESTS": ("Systèmes invités", "Sistemas invitados", "Gastaj sistemoj"),
    "CLI": ("Ligne de commande", "Línea de órdenes", "Komandlinio"),
    "CATALOG": ("Catalogue d'images", "Catálogo de imágenes", "Katalogo de bildoj"),
    "STORAGE": ("Disques et stockage", "Discos y almacenamiento", "Diskoj kaj konservado"),
    "GPU": ("Cartes graphiques", "Gráficos", "Grafiko"),
    "HOSTS": ("Hôtes pris en charge", "Anfitriones compatibles", "Subtenataj gastigantoj"),
    "REMOTE": ("Hôtes distants", "Anfitriones remotos", "Foraj gastigantoj"),
    "REST": ("API REST", "API REST", "REST-API"),
    "MCP": ("Serveur MCP", "Servidor MCP", "MCP-servilo"),
    "FEATURES": ("État des fonctions", "Estado de las funciones", "Stato de la funkcioj"),
    "BUNDLED-SOFTWARE": ("Logiciels inclus", "Programas incluidos", "Inkluzivitaj programoj"),
}
WORDS.update({f"doc-{doc}": (label, *DOC_LABELS[doc]) for doc, label in DOCS})


def t(key, tag="span", extra=""):
    return f'<{tag} data-t="{key}"{extra}>{html.escape(WORDS[key][0])}</{tag}>'


def band(icon, title, tag="h2"):
    return f'<{tag} class="band"><img src="icons/{icon}.svg" alt="">{title}</{tag}>'


def window(icon, title, body):
    return f'<section class="window">{band(icon, title)}<div class="body">{body}</div></section>'


def page(name, title, current, content):
    words = {lang: {key: values[i] for key, values in WORDS.items()} for i, lang in enumerate(LANGS)}
    nav = "".join(
        f'<a class="btn{" on" if key == current else ""}" href="{href}"><img src="icons/{icon}.svg" alt="">{t(key)}</a>'
        for key, href, icon in [("home", "index.html", "general"), ("download", "download.html", "download"),
                                ("docs", "docs.html", "log")])
    buttons = "".join(f'<button type="button" data-lang="{lang}">{lang.upper()}</button>' for lang in LANGS)
    document = f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'self'"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{html.escape(title)}</title><link rel="icon" href="cubeo.svg"><link rel="stylesheet" href="style.css"></head>
<body><header><div class="wrap"><a class="brand" href="index.html"><img src="cubeo.svg" alt="">Cubeo</a>
<div class="lang">{buttons}</div>
<nav class="actions top">{nav}<a class="btn" href="https://github.com/{REPO}">{GITHUB_MARK}{t("source")}<span class="stars">&#9733; {STARS}</span></a></nav></div></header>
<main class="wrap">{content}</main>
<footer><div class="wrap">{t("license")}</div></footer>
<script type="application/json" id="words">{json.dumps(words, ensure_ascii=False).replace("<", "\\u003c")}</script>
<script src="site.js"></script></body></html>
"""
    (OUT / name).write_text(clean_links(document), encoding="utf-8")


def clean_links(document):
    """Links without ".html": GitHub Pages serves download.html at /download."""
    document = document.replace('href="index.html"', 'href="./"')
    return re.sub(r'href="([a-z0-9-]+)\.html(?=[#"])', r'href="\1', document)


def home():
    hero = (f'<div class="hero"><div>{t("title", "h1")}{t("intro", "p")}'
            f'<div class="actions"><a class="btn" href="download.html"><img src="icons/download.svg" alt="">{t("get")}</a>'
            f'</div></div><img src="manager.png" width="1000" height="700" alt="Cubeo"></div>')
    cards = "".join(
        f'<div class="card"><img src="icons/{icon}.svg" alt=""><div>{t(key, "h3")}{t(key + "2", "p")}</div></div>'
        for key, icon in [("create", "new"), ("import", "add"), ("snap", "snapshot"), ("cli", "serial")])
    page("index.html", "Cubeo", "home",
         f'<section class="window"><div class="body">{hero}</div></section>'
         + window("settings", t("what"), f'<div class="grid">{cards}</div>'))


def markdown(text):
    return subprocess.run(["pandoc", "-f", "gfm", "-t", "html"], input=text, capture_output=True, text=True,
                          check=True).stdout


def plain_notes(text):
    """Commit subjects as a list of plain text: no Markdown, so no link or image can come from one."""
    items, other = [], []
    for line in text.splitlines():
        line = line.strip().replace("`", "")
        if line.startswith("#"):
            continue
        if line.startswith("- "):
            items.append(f"<li>{html.escape(line[2:])}</li>")
        elif line and not line.startswith("**Full Changelog**"):
            other.append(f"<p>{html.escape(line)}</p>")
    return (f"<ul>{''.join(items)}</ul>" if items else "") + "".join(other)


def requirements():
    rows = "".join(f'<tr>{t(key, "td")}{t(key + "2", "td")}</tr>'
                   for key in ["install", "libs", "bundled", "optional", "build"])
    return window("settings", t("need"),
                  f'<div class="scroll"><table><tr>{t("for", "th")}{t("required", "th")}</tr>{rows}</table></div>')


def releases_page(releases):
    blocks = []
    for index, release in enumerate(releases):
        rows = "".join(
            f'<tr><td><a href="{html.escape(a["url"])}">{html.escape(a["name"])}</a></td>'
            f'<td>{a["size"] / 1_000_000:.0f} MB</td></tr>'
            for a in release["assets"] if not a["name"].endswith(".zsync"))
        # Release notes are commit subjects: shown as text, never as markup of their own.
        notes = release["body"].split("## Linux")[0].replace("## Changes", "").strip()
        notes = plain_notes(notes)
        title = (f'{t("latest")} · ' if index == 0 else "") + html.escape(release["tagName"])
        blocks.append(window(
            "download", title,
            f'<p>{html.escape(release["publishedAt"][:10])}</p><div class="scroll"><table><tr>{t("file", "th")}'
            f'{t("size", "th")}</tr>{rows}</table></div><details{" open" if index == 0 else ""}>'
            f'{t("notes", "summary")}{notes}</details>'))
    blocks.insert(1, requirements())
    page("download.html", "Cubeo · Download", "download", "".join(blocks))


def doc_link(match):
    target, anchor = match.group(1), match.group(2) or ""
    name = Path(target).stem
    if target.endswith(".md") and any(name == doc for doc, _ in DOCS):
        return f'href="doc-{name.lower()}.html{anchor}"'
    resolved = (ROOT / "docs" / target).resolve()
    if resolved.is_relative_to(ROOT):
        return f'href="{BLOB}{resolved.relative_to(ROOT).as_posix()}{anchor}"'
    return match.group(0)


def translation(doc, lang, source):
    """The stored translation of a page, while it was made from the current English text."""
    path = ROOT / "docs" / "i18n" / "site" / lang / f"{doc}.html"
    if not path.is_file():
        return None
    first, _, body = path.read_text(encoding="utf-8").partition("\n")
    return body if first == f"<!-- en: {hashlib.sha256(source.encode()).hexdigest()} -->" else None


def prepare(body):
    """Pictures copied and links rewritten for the website."""
    body = re.sub(r'<img src="([^"]+)"[^>]*>', lambda m: "" if Path(m[1]).name in STALE else m[0], body)
    for image in re.findall(r'<img src="([^":]+)"', body):
        source = (ROOT / "docs" / image).resolve()
        if source.is_file() and source.is_relative_to(ROOT):
            shutil.copy(source, OUT / source.name)
            body = body.replace(f'src="{image}"', f'src="{source.name}"')
    body = re.sub(r'href="(?![a-z]+:|#)([^"#]+)(#[^"]*)?"', doc_link, body)
    return body.replace("<table", '<div class="scroll"><table').replace("</table>", "</table></div>")


def docs_pages():
    def toc(current):
        items = "".join(f'<li><a class="{"on" if doc == current else ""}" href="doc-{doc.lower()}.html">{t("doc-" + doc)}</a></li>'
                        for doc, label in DOCS)
        return f'<nav class="window">{band("log", t("docs"))}<ul class="toc">{items}</ul></nav>'

    for doc, label in DOCS:
        source = (ROOT / "docs" / f"{doc}.md").read_text(encoding="utf-8")
        english = markdown(source)
        bodies = []
        for lang in LANGS:
            text = english if lang == "en" else translation(doc, lang, source)
            # Which note goes with the text: none for English, "machine translation", or "in English".
            note = "" if lang == "en" else t("machine" if text else "english", "p")
            hidden = "" if lang == "en" else " hidden"
            body = prepare(text or english)
            if lang != "en":
                # The four texts share one page: each language needs anchors of its own.
                body = re.sub(r'(\bid="|href="#)', lambda m: f"{m[1]}{lang}--", body)
            bodies.append(f'<div class="body" data-body="{lang}"{hidden}>{note}{body}</div>')
        content = f'<div class="docs">{toc(doc)}<article class="window">{"".join(bodies)}</article></div>'
        page(f"doc-{doc.lower()}.html", f"Cubeo · {label}", "docs", content)
        if doc == DOCS[0][0]:
            page("docs.html", "Cubeo · Documentation", "docs", content)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--releases", type=Path, help="JSON list of releases, instead of asking gh")
    parser.add_argument("--stars", type=int, help="number of stars, instead of asking gh")
    args = parser.parse_args()
    global STARS
    if args.stars is None:
        count = subprocess.run(["gh", "api", f"repos/{REPO}", "-q", ".stargazers_count"], capture_output=True,
                               text=True, check=True)
        STARS = int(count.stdout)
    else:
        STARS = args.stars
    if args.releases:
        releases = json.loads(args.releases.read_text(encoding="utf-8"))
    else:
        def gh(*words):
            return json.loads(subprocess.run(["gh", "-R", REPO, "release", *words], capture_output=True, text=True,
                                             check=True).stdout)
        releases = [gh("view", r["tagName"], "--json", "tagName,publishedAt,body,assets")
                    for r in gh("list", "--exclude-drafts", "--limit", "1000", "--json", "tagName")]
    shutil.rmtree(OUT, ignore_errors=True)
    (OUT / "icons").mkdir(parents=True)
    for icon in (ROOT / "assets" / "toolbar").glob("*.svg"):
        shutil.copy(icon, OUT / "icons")
    for source in ["docs/site/style.css", "docs/site/site.js", "assets/app-icon/cubeo.svg", "docs/manager.png"]:
        shutil.copy(ROOT / source, OUT)
    home()
    releases_page(releases)
    docs_pages()
    print(f"Site written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
