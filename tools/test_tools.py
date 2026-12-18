import hashlib
import io
from pathlib import Path
import tempfile
import unittest
from zipfile import ZipFile

from balance import study
from release import package
from telemetry import analyze


class Helpers(unittest.TestCase):
    def test_regroup(self):
        log = io.StringIO()
        results = list(study(2, 42, log))
        for row in results:
            del row["first_seed"]
        self.assertEqual(analyze(log.getvalue().splitlines()), results)
        with self.assertRaises(ValueError):
            analyze(["{}"])

    def test_package(self):
        with tempfile.TemporaryDirectory() as d:
            binary = Path(d) / "echo-rebirth"
            binary.write_bytes(b"sample")
            dest = package(binary, Path(d), True)
            with ZipFile(dest) as archive:
                self.assertEqual(archive.read(binary.name), b"sample")
                self.assertEqual(set(archive.namelist()), {binary.name, "README.md", "FONT-LICENSE.txt"})
            self.assertEqual(dest.with_suffix(".zip.sha256").read_text().split()[0],
                             hashlib.sha256(dest.read_bytes()).hexdigest())
