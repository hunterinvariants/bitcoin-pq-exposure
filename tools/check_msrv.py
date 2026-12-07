#!/usr/bin/env python3
"""Check that every crate in Cargo.lock builds with the Rust version that
Cargo.toml names in `rust-version`.

    python3 tools/check_msrv.py

An update that pulls in a crate needing a newer Rust is named here, with the
version it needs, before a build on the older Rust fails. A crate counts as
needing the Rust version it states in `rust-version`, or the first version of
its edition if that is higher. A crate that states neither is left to the
tests on the older Rust. Runs `cargo metadata --locked`; standard library
only otherwise.
"""
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The first Rust version of each edition.
EDITIONS = {"2015": (1, 0, 0), "2018": (1, 31, 0), "2021": (1, 56, 0), "2024": (1, 85, 0)}


def version(text):
    """`1.82` or `1.82.0` as (1, 82, 0)."""
    parts = [int(p) for p in text.split(".")]
    return tuple(parts + [0] * (3 - len(parts)))


def shown(v):
    return ".".join(map(str, v))


def needs(package):
    """The Rust version a package needs, as far as its manifest says."""
    found = [EDITIONS.get(package.get("edition"), (1, 0, 0))]
    if package.get("rust_version"):
        found.append(version(package["rust_version"]))
    return max(found)


def main():
    metadata = json.loads(subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--all-features"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout)
    locked = {node["id"] for node in metadata["resolve"]["nodes"]}
    packages = [p for p in metadata["packages"] if p["id"] in locked]
    own = next(p for p in packages if p["id"] == metadata["resolve"]["root"])
    if not own.get("rust_version"):
        sys.exit(f"{own['name']} names no rust-version in Cargo.toml")
    msrv = version(own["rust_version"])
    above = sorted((p["name"], p["version"], needs(p)) for p in packages if needs(p) > msrv)
    for name, ver, need in above:
        print(f"{name} {ver} needs Rust {shown(need)}, above the rust-version {own['rust_version']} of {own['name']}")
    if above:
        sys.exit(1)
    print(f"{len(packages) - 1} crates in Cargo.lock, none needs a Rust newer than {own['rust_version']}")


if __name__ == "__main__":
    main()
