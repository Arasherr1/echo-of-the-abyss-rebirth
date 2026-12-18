import json
import tempfile
import unittest
from pathlib import Path

import data


class Tables(unittest.TestCase):
    def test_committed_tables_match(self):
        data.generate(check=True)

    def test_rejects_bad_design(self):
        for change in (
            lambda d: d["regions"].pop(),
            lambda d: d["balance"].update(regen=float("nan")),
            lambda d: d["enemies"]["Wraith"].update(hp=-1),
            lambda d: d["regions"][0]["foes"][0].update(position=[-3, 0]),
            lambda d: d["regions"][1].update(first="Heaven"),
            lambda d: d["regions"][2]["foes"][0].update(kind="Sentinel"),
            lambda d: d["regions"][2].update(extra=True),
        ):
            design = json.loads(data.SOURCE.read_text())
            change(design)
            with self.assertRaises(ValueError):
                data.compile_tables(design)

    def test_stale_file_and_duplicate_key(self):
        with tempfile.TemporaryDirectory() as folder:
            target = Path(folder)
            data.generate(output=target)
            (target / "balance.json").write_text("[]")
            with self.assertRaisesRegex(ValueError, "stale"):
                data.generate(check=True, output=target)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            data.unique([("hp", 1), ("hp", 2)])
