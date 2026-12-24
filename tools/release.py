"""Build the native game and package the binary with README and a SHA-256 digest."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import subprocess
import tomllib
from zipfile import ZipFile, ZIP_DEFLATED

ROOT = Path(__file__).resolve().parents[1]


def build(debug):
    command = ["cargo", "build", "--locked", "-p", "echo-rebirth", "--bin",
               "echo-rebirth", "--message-format=json-render-diagnostics"]
    if not debug:
        command.append("--release")
    result = subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    artifacts = (json.loads(line) for line in result.stdout.splitlines())
    [binary] = [Path(item["executable"]) for item in artifacts
                if item.get("executable") and item["target"]["name"] == "echo-rebirth"]
    return binary


def package(binary, folder, debug):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    name = f"echo-rebirth-{version}-{platform.system()}-{platform.machine()}"
    folder.mkdir(parents=True, exist_ok=True)
    dest = folder / (name + ("-debug.zip" if debug else ".zip"))
    with ZipFile(dest, "w", compression=ZIP_DEFLATED) as archive:
        archive.write(binary, binary.name)
        archive.write(ROOT / "README.md", "README.md")
        archive.write(ROOT / "assets/fonts/LICENSE.txt", "FONT-LICENSE.txt")
    with dest.open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    dest.with_suffix(".zip.sha256").write_text(f"{digest}  {dest.name}\n", encoding="ascii")
    return dest


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--debug", action="store_true", help="package a development build")
    args = parser.parse_args()
    print(package(build(args.debug), ROOT / "dist", args.debug))
