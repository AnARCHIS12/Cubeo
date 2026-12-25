#!/usr/bin/env python3
"""A translation server must not be able to add markup to the website."""
import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("translate_docs", Path(__file__).with_name("translate-docs.py"))
translate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(translate)

SENT, CODES = translate.mask('Run <code>list</code>, see <a href="HOSTS.md">hosts</a>.')


class Accept(unittest.TestCase):
    def test_translation_keeps_its_code_and_link(self):
        got = SENT.replace("Run", "Lancez").replace("hosts</a>", "les hôtes</a>")
        self.assertEqual(translate.accept(SENT, got, CODES),
                         'Lancez <code>list</code>, see <a href="HOSTS.md">les hôtes</a>.')

    def test_added_markup_is_refused(self):
        for extra in ["<script>x()</script>", "<img src=x onerror=x()>", "<img src=x onerror=x()//", "<!-- c",
                      "<!x>", "<?x>", '<a href="javascript:x()">y</a>']:
            self.assertIsNone(translate.accept(SENT, SENT + extra, CODES), extra)

    def test_changed_link_is_refused(self):
        self.assertIsNone(translate.accept(SENT, SENT.replace("HOSTS.md", "https://example.org"), CODES))

    def test_text_is_escaped(self):
        got = translate.accept(SENT, SENT.replace("Run", "a &lt;b&gt; c"), CODES)
        self.assertIn("a &lt;b&gt; c", got)


if __name__ == "__main__":
    unittest.main()
