#!/usr/bin/env python3
"""Translate the website's documentation with a LibreTranslate server, into docs/i18n/site/<lang>/.

Code is never sent for translation, and a sentence whose markup does not come back unchanged stays in English.
Each page records the English text it was made from: site.py shows English again once that text changes.

    python3 scripts/translate-docs.py --server https://translate.example.org
"""
import argparse
import hashlib
import html
import importlib.util
import json
import re
import time
import urllib.error
import urllib.request
from html.parser import HTMLParser
from pathlib import Path

# scripts/site.py, by path: the standard library has a module of the same name.
_SPEC = importlib.util.spec_from_file_location("cubeo_site", Path(__file__).with_name("site.py"))
site_parts = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(site_parts)

BLOCK = re.compile(r"(<pre\b.*?</pre>|</?(?:p|h[1-6]|ul|ol|li|table|thead|tbody|tr|td|th|blockquote|div|hr|br|colgroup|"
                   r"col|figure|figcaption|dl|dt|dd)\b[^>]*>)", re.S)
CODE = re.compile(r"<code\b[^>]*>.*?</code>", re.S)


class Markup(HTMLParser):
    """A fragment as its tags and its text. Anything else in it (comment, declaration, cut tag) is refused."""

    def __init__(self, fragment):
        super().__init__()
        self.tags, self.events, self.clean = [], [], True
        self.feed(fragment)
        # What the parser could not finish stays in its buffer, and close() would pass it on as text.
        self.clean = self.clean and "<" not in self.rawdata
        self.close()

    def add(self, tag, attrs, raw):
        key = (tag, tuple(sorted((k, v or "") for k, v in attrs if k != "alt")))
        self.tags.append(key)
        self.events.append((key, raw))

    def handle_starttag(self, tag, attrs):
        self.add(tag, attrs, self.get_starttag_text())

    def handle_startendtag(self, tag, attrs):
        self.handle_starttag(tag, attrs)

    def handle_endtag(self, tag):
        self.add("/" + tag, [], f"</{tag}>")

    def handle_data(self, data):
        self.events.append((None, data))

    def handle_comment(self, data):
        self.clean = False

    handle_decl = unknown_decl = handle_pi = handle_comment


def mask(segment):
    codes = []

    def keep(match):
        codes.append(match.group(0))
        return f'<span translate="no" id="k{len(codes) - 1}"></span>'

    return CODE.sub(keep, " ".join(segment.split())), codes


def accept(sent, got, codes):
    """The translation rebuilt from the tags that were sent and escaped text, or None when it cannot be trusted."""
    before, after = Markup(sent), Markup(got)
    if not after.clean or sorted(before.tags) != sorted(after.tags) or len(got) > 2 * len(sent) + 60:
        return None
    original = {key: raw for key, raw in before.events if key is not None}
    built = "".join(html.escape(value, quote=False) if key is None else original[key] for key, value in after.events)
    for index, code in enumerate(codes):
        built, count = re.subn(rf'<span\b[^>]*\bid="k{index}"[^>]*></span>', lambda _: code, built)
        if count != 1:
            return None
    return built


def request(server, texts, lang):
    body = json.dumps({"q": texts, "source": "en", "target": lang, "format": "html"}).encode()
    headers = {"Content-Type": "application/json", "User-Agent": "docs-translator"}
    for attempt in range(1, 6):
        try:
            question = urllib.request.Request(f"{server}/translate", body, headers)
            with urllib.request.urlopen(question, timeout=600) as answer:
                result = json.load(answer)["translatedText"]
            break
        except (urllib.error.URLError, TimeoutError) as error:
            if attempt == 5:
                raise
            print(f"server not answering ({error}), trying again in {attempt} min", flush=True)
            time.sleep(60 * attempt)
    if len(result) != len(texts):
        raise ValueError("the server answered with a different number of texts")
    return result


def translate_page(server, doc, lang):
    source = (site_parts.ROOT / "docs" / f"{doc}.md").read_text(encoding="utf-8")
    digest = hashlib.sha256(source.encode()).hexdigest()
    target = site_parts.ROOT / "docs" / "i18n" / "site" / lang / f"{doc}.html"
    if target.is_file() and target.read_text(encoding="utf-8").startswith(f"<!-- en: {digest} -->"):
        return
    parts = BLOCK.split(site_parts.markdown(source))
    wanted = [i for i in range(0, len(parts), 2) if re.search(r"[A-Za-z]{2}", CODE.sub("", parts[i]))]
    masked = {i: mask(parts[i]) for i in wanted}
    batches, size = [[]], 0
    for i in wanted:
        if size > 1500:
            batches.append([])
            size = 0
        batches[-1].append(i)
        size += len(masked[i][0])
    kept = 0
    for batch in filter(None, batches):
        for i, got in zip(batch, request(server, [masked[i][0] for i in batch], lang)):
            done = accept(masked[i][0], got, masked[i][1])
            kept += done is None
            if done is not None:
                parts[i] = done
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(f"<!-- en: {digest} -->\n" + "".join(parts), encoding="utf-8")
    print(f"{lang} {doc}: {len(wanted)} texts, {kept} left in English", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--server", required=True)
    parser.add_argument("--docs", nargs="*", default=[d for d, _ in site_parts.DOCS if d != "CLI"])
    parser.add_argument("--langs", nargs="*", default=["fr", "es", "eo"])
    args = parser.parse_args()
    if not args.server.startswith(("https://", "http://localhost", "http://127.0.0.1")):
        parser.error("the server must be reached over https")
    # One request at a time: several at once took a small server down.
    for lang in args.langs:
        for doc in args.docs:
            translate_page(args.server.rstrip("/"), doc, lang)


if __name__ == "__main__":
    main()
