#!/usr/bin/env python3
"""Fetch the third-party pieces of the web demo, each pinned by a hash.

docs/research/web-demo.md §12-§13. Nothing here is committed: the files land
in ``target/web-demo/vendor/`` and are checked every time, so a piece that
changed upstream stops the build instead of entering it.

  python tools/web_demo/fetch.py              # download what is missing, verify all
  python tools/web_demo/fetch.py --check      # verify only; download nothing
  python tools/web_demo/fetch.py --self-test  # the fallback's arms, offline

A saved machine state restores only on the exact emulator build that made it,
so the emulator is taken from its versioned npm package and not from the
repository's rolling ``latest`` release.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import io
import struct
import sys
import tarfile
import urllib.error
import urllib.parse
import urllib.request
from collections.abc import Callable
from pathlib import Path

from paths import ROOT, VENDOR

# The commit of copy/v86 the BIOS images are read from.
V86_COMMIT = "315b2b0b758703ef0e6cc7b4088d6068f83f3c20"
ALPINE = "https://dl-cdn.alpinelinux.org/alpine/v3.24/releases/x86"

# Where a piece is looked for when its own host does not answer, each one
# checked on 2026-12-20 to serve the pinned bytes. Every download is pinned by a
# hash, so a mirror needs no trust: whichever source answers, the file is the
# one the hash names or it is not used. They are here because of the release of
# 0.32.1: musl.libc.org hung on HTTPS, and the release went to its draft without
# the demo - the day of 0.26.0 again, after build_i686.sh had been given
# mirrors and this script had not (docs/lessons.md §10).
ALPINE_MIRROR = "https://mirror.leaseweb.com/alpine/v3.24/releases/x86"
V86_MIRROR = f"https://cdn.jsdelivr.net/gh/copy/v86@{V86_COMMIT}"
NPM_MIRROR = "https://registry.npmmirror.com"
# The musl release Alpine's image carries; its COPYRIGHT is fetched below.
MUSL = "1.2.6"

# Where every npm package keeps its licence, and what it says of itself - its
# name, version and licence, which the manifest reads (manifest.py).
NPM_LICENCE = "package/LICENSE"
NPM_RECORD = "package/package.json"

# An npm package: its registry tarball, the registry's own integrity value
# (sha512, base64), and the members taken out of it.
PACKAGES = [
    {
        "name": "v86 0.5.473",
        "url": "https://registry.npmjs.org/v86/-/v86-0.5.473.tgz",
        "mirrors": [f"{NPM_MIRROR}/v86/-/v86-0.5.473.tgz"],
        "sha512": "mNHB0DXDmfxn0CrlqCmlgMR1W7aKuD+sHmSctLcTROOwpOvbE4qsAhmaE6Vy+riQfcE4PfA2xvW59/ZXsYnHNw==",
        "members": {
            "package/build/libv86.js": "libv86.js",
            "package/build/libv86.mjs": "libv86.mjs",
            "package/build/v86.wasm": "v86.wasm",
            NPM_LICENCE: "LICENSE.v86",
            # What the package says of itself: the manifest's version and licence.
            NPM_RECORD: "v86.package.json",
        },
    },
    {
        "name": "@xterm/xterm 6.0.0",
        "url": "https://registry.npmjs.org/@xterm/xterm/-/xterm-6.0.0.tgz",
        "mirrors": [f"{NPM_MIRROR}/@xterm/xterm/-/xterm-6.0.0.tgz"],
        "sha512": "TQwDdQGtwwDt+2cgKDLn0IRaSxYu1tSUjgKarSDkUM0ZNiSRXFpjxEsvc/Zgc5kq5omJ+V0a8/kIM2WD3sMOYg==",
        "members": {
            "package/lib/xterm.js": "xterm.js",
            "package/css/xterm.css": "xterm.css",
            NPM_LICENCE: "LICENSE.xterm",
            NPM_RECORD: "xterm.package.json",
        },
    },
    # The terminal's WebGL renderer, the release made with the terminal's own.
    # It draws box-drawing and block characters itself, on the cell grid; the
    # default renderer sets them as the typeface's glyphs, which at a display
    # scale of 100% or 125% leave gaps between rows and teeth where a table's
    # lines meet (docs/research/web-demo.md §14.7).
    {
        "name": "@xterm/addon-webgl 0.19.0",
        "url": "https://registry.npmjs.org/@xterm/addon-webgl/-/addon-webgl-0.19.0.tgz",
        "mirrors": [f"{NPM_MIRROR}/@xterm/addon-webgl/-/addon-webgl-0.19.0.tgz"],
        "sha512": "b3fMOsyLVuCeNJWxolACEUED0vm7qC0cy4wRvf3oURSzDTYVQiGPhTnhWZwIHdvC48Y+oLhvYXnY4XDXPoJo6A==",
        "members": {
            "package/lib/addon-webgl.js": "xterm-webgl.js",
            NPM_LICENCE: "LICENSE.xterm-webgl",
            NPM_RECORD: "xterm-webgl.package.json",
        },
    },
]

# A single file: where it comes from, its sha256, the name it gets.
FILES = [
    {
        "name": "seabios.bin",
        "url": f"https://raw.githubusercontent.com/copy/v86/{V86_COMMIT}/bios/seabios.bin",
        "mirrors": [f"{V86_MIRROR}/bios/seabios.bin"],
        "sha256": "73e3f359102e3a9982c35fce98eb7cd08f18303ac7f1ba6ebfbe6cdc1c244d98",
    },
    {
        "name": "vgabios.bin",
        "url": f"https://raw.githubusercontent.com/copy/v86/{V86_COMMIT}/bios/vgabios.bin",
        "mirrors": [f"{V86_MIRROR}/bios/vgabios.bin"],
        "sha256": "a4bc0d80cc3ca028c73dafa8fee396b8d054ce87ebd8abfbd31b06b437607880",
    },
    # The guest (docs/research/web-demo.md §13.1, F6): Alpine's release images.
    # A branch keeps only the newest build of a package, so a package pinned by
    # hash stops resolving within weeks; a release's images are kept for good,
    # and each has its sha256 published beside it.
    {
        "name": "alpine-virt-3.24.4-x86.iso",
        "url": f"{ALPINE}/alpine-virt-3.24.4-x86.iso",
        "mirrors": [f"{ALPINE_MIRROR}/alpine-virt-3.24.4-x86.iso"],
        "sha256": "cccf118b601128c81007b98260b9778be077c586c1fd12e04023cb975cc7f4a1",
        # The kernel: Linux 6.18.60, Alpine's `linux-virt`.
        "iso_members": {("BOOT", "VMLINUZ_VIRT.;1"): "vmlinuz-virt"},
    },
    {
        "name": "alpine-minirootfs-3.24.4-x86.tar.gz",
        "url": f"{ALPINE}/alpine-minirootfs-3.24.4-x86.tar.gz",
        "mirrors": [f"{ALPINE_MIRROR}/alpine-minirootfs-3.24.4-x86.tar.gz"],
        "sha256": "df793865bf166c10acaad3a4d5d40498f9ee3f89fa405d39c7f540464fb3b0c1",
        # The shell /init runs in, the C library it is linked against, and the
        # image's own record of its packages - each one's version, licence and
        # the commit of Alpine's build files it was made from (manifest.py).
        "tar_members": {
            "./bin/busybox": "busybox",
            "./lib/ld-musl-i386.so.1": "ld-musl-i386.so.1",
            "./lib/apk/db/installed": "alpine-installed",
            "./etc/alpine-release": "alpine-release",
        },
    },
    # musl's copyright notice, which its licence requires to travel with the
    # library; Alpine's image carries the library without it. The version is the
    # one the image's record names - manifest.py refuses a mismatch.
    # Alpine keeps the source it builds the image's musl from, and Debian the
    # upstream tarball as its `orig`: the same bytes. Debian's goes when its musl
    # moves past this version - the pin moves with Alpine's image anyway.
    {
        "name": f"musl-{MUSL}.tar.gz",
        "url": f"https://musl.libc.org/releases/musl-{MUSL}.tar.gz",
        "mirrors": [
            f"https://distfiles.alpinelinux.org/distfiles/v3.24/musl-{MUSL}.tar.gz",
            f"https://deb.debian.org/debian/pool/main/m/musl/musl_{MUSL}.orig.tar.gz",
        ],
        "sha256": "d585fd3b613c66151fc3249e8ed44f77020cb5e6c1e635a616d3f9f82460512a",
        "tar_members": {f"musl-{MUSL}/COPYRIGHT": "COPYRIGHT.musl"},
    },
]


def download(url: str) -> bytes:
    """The body at `url`, over HTTPS at every hop. A minute for each wait - the
    connection, then each read - and one try: a host that is down does not
    refuse, it hangs, and the next source is the retry."""
    request = urllib.request.Request(url, headers={"User-Agent": "web-demo-fetch"})
    with urllib.request.urlopen(request, timeout=60) as response:
        if not response.geturl().startswith("https://"):
            raise ValueError(f"redirected to {response.geturl()}")
        return response.read()


def download_pinned(
    name: str, sources: list[str], pinned: Callable[[bytes], bool], get: Callable[[str], bytes] = download
) -> tuple[bytes | None, list[str]]:
    """The file `pinned` accepts (its hash checked), from the first of
    `sources` that has it, and why each source before it was passed over: the
    error, or another file under the name (a moved page, a newer build). `None`
    when none has it. build_i686.sh does the same for its packages, in shell."""
    passed: list[str] = []
    for source in sources:
        host = urllib.parse.urlsplit(source).netloc
        try:
            data = get(source)
        except (OSError, ValueError) as err:  # URLError and HTTPError are OSErrors
            passed.append(f"{name}: not from {host}: {err}")
            continue
        if not pinned(data):
            passed.append(f"{name}: not from {host}: not the pinned file")
            continue
        return data, passed
    return None, passed


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha512_b64(data: bytes) -> str:
    return base64.b64encode(hashlib.sha512(data).digest()).decode()


def fetch_pinned(entry: dict, path: Path, pinned: Callable[[bytes], bool]) -> list[str]:
    """Downloads `entry` to `path` from its own URL or one of its mirrors,
    saying which sources were passed over and why."""
    sources = [entry["url"], *entry.get("mirrors", [])]
    found, passed = download_pinned(entry["name"], sources, pinned)
    for line in passed:
        print(line, file=sys.stderr)
    if found is None:
        return [f"{entry['name']} is at none of its {len(sources)} sources"]
    if passed:
        print(f"{entry['name']}: from {urllib.parse.urlsplit(sources[len(passed)]).netloc}")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(found)
    return []


def fetch_package(package: dict, check_only: bool) -> list[str]:
    """Returns the problems found; an empty list means the package is in place."""
    archive = VENDOR / "archives" / package["url"].rsplit("/", 1)[1]
    if not archive.exists():
        if check_only:
            return [f"{package['name']}: {archive.name} is not downloaded"]
        problems = fetch_pinned(package, archive, lambda data: sha512_b64(data) == package["sha512"])
        if problems:
            return problems
    data = archive.read_bytes()
    if sha512_b64(data) != package["sha512"]:
        return [f"{package['name']}: {archive.name} does not match its pinned sha512"]
    # Only the named members leave the archive, each under a name chosen here:
    # nothing in the tarball decides where a file is written.
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        for member, target in package["members"].items():
            source = tar.extractfile(member)
            if source is None:
                return [f"{package['name']}: no {member} in {archive.name}"]
            (VENDOR / target).write_bytes(source.read())
    return []


def iso_file(image: bytes, directory: str, name: str) -> bytes | None:
    """One file out of an ISO 9660 image, by the names of its primary volume
    descriptor: `name` in the root's `directory`. Enough of the format for
    that and no more - the image's hash is what vouches for the bytes."""
    sector = 2048

    def records(extent: int, size: int):
        data = image[extent * sector : extent * sector + size]
        at = 0
        while at < len(data):
            length = data[at]
            if length == 0:  # the rest of this sector is padding
                at = (at // sector + 1) * sector
                continue
            record = data[at : at + length]
            where, how_long = struct.unpack_from("<I", record, 2)[0], struct.unpack_from("<I", record, 10)[0]
            yield record[33 : 33 + record[32]].decode("ascii", "replace"), where, how_long
            at += length

    primary = image[16 * sector : 17 * sector]
    if primary[0] != 1 or primary[1:6] != b"CD001":
        return None
    root = primary[156:190]
    listing = records(struct.unpack_from("<I", root, 2)[0], struct.unpack_from("<I", root, 10)[0])
    inside = next(((where, size) for entry, where, size in listing if entry == directory), None)
    if inside is None:
        return None
    found = next(((where, size) for entry, where, size in records(*inside) if entry == name), None)
    if found is None:
        return None
    return image[found[0] * sector : found[0] * sector + found[1]]


def fetch_file(item: dict, check_only: bool) -> list[str]:
    path = VENDOR / item["name"]
    if not path.exists():
        if check_only:
            return [f"{item['name']} is not downloaded"]
        problems = fetch_pinned(item, path, lambda data: sha256(data) == item["sha256"])
        if problems:
            return problems
    data = path.read_bytes()
    if sha256(data) != item["sha256"]:
        return [f"{item['name']} does not match its pinned sha256"]
    # What is taken out of an image is named here, as with the packages.
    for (directory, name), target in item.get("iso_members", {}).items():
        member = iso_file(data, directory, name)
        if member is None:
            return [f"{item['name']}: no {directory}/{name} in the image"]
        (VENDOR / target).write_bytes(member)
    if "tar_members" in item:
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
            for member, target in item["tar_members"].items():
                source = tar.extractfile(member)
                if source is None:
                    return [f"{item['name']}: no {member} in the archive"]
                (VENDOR / target).write_bytes(source.read())
    return []


# --------------------------------------------------------------------- tests
# The self-test's sources, each named by what it does with a request: it does
# not answer, serves another file under the name, no longer has the file, sends
# it on over plain HTTP, has it.
DOWN = "https://down.example/f"
MOVED = "https://moved.example/f"
GONE = "https://gone.example/f"
REDIRECTED = "https://redirected.example/f"
HAS = "https://has.example/f"

# The file the self-test's pin accepts, and one it does not.
GOOD = b"the pinned file"
OTHER = b"a newer build"

ANSWERS: dict[str, bytes | Exception] = {
    DOWN: urllib.error.URLError(OSError(101, "Network is unreachable")),
    MOVED: OTHER,
    GONE: urllib.error.HTTPError(GONE, 404, "Not Found", None, None),
    REDIRECTED: ValueError("redirected to http://plain.example/f"),
    HAS: GOOD,
}


class Answer:
    """What `urlopen` returns, as far as `download` reads it: the address the
    request ended on, and the body."""

    def __init__(self, url: str) -> None:
        self.url = url

    def __enter__(self):
        return self

    def __exit__(self, *_: object) -> None:
        return None

    def geturl(self) -> str:
        return self.url

    def read(self) -> bytes:
        return GOOD


def _answer(url: str) -> bytes:
    """`download`'s stand-in: what `ANSWERS` holds for `url`, raised or returned."""
    answer = ANSWERS[url]
    if isinstance(answer, Exception):
        raise answer
    return answer


def _expect(failures: list[str], what: str, sources: list[str], want: bytes | None, reasons: list[str]) -> None:
    """Record a failure unless `sources` give `want`, those before it passed
    over for `reasons`."""
    found, passed = download_pinned("f", sources, lambda data: data == GOOD, _answer)
    if found != want:
        failures.append(f"{what}: got {found!r}, want {want!r}")
    if len(passed) != len(reasons) or any(r not in p for r, p in zip(reasons, passed)):
        failures.append(f"{what}: passed over {passed}, want {reasons}")


def _check_fallback(failures: list[str]) -> None:
    """Which source a file is taken from, and what is said of the others."""
    _expect(failures, "its own host first", [HAS, DOWN], GOOD, [])
    _expect(
        failures,
        "a host that is down, then one with another file, then the pin",
        [DOWN, MOVED, HAS],
        GOOD,
        ["not from down.example: <urlopen error", "not from moved.example: not the pinned file"],
    )
    _expect(
        failures,
        "none has it",
        [GONE, REDIRECTED, MOVED],
        None,
        ["not from gone.example: HTTP Error 404", "not from redirected.example: redirected to http://", "not the pinned file"],
    )


def _check_redirects(failures: list[str]) -> None:
    """A download ends on HTTPS or is refused: urllib follows a redirect to
    plain HTTP by itself, so the final address is what is checked."""
    real = urllib.request.urlopen
    try:
        urllib.request.urlopen = lambda _request, timeout: Answer("http://plain.example/f")
        try:
            download(REDIRECTED)
            failures.append("a redirect to plain HTTP was followed")
        except ValueError:
            pass
        urllib.request.urlopen = lambda _request, timeout: Answer("https://elsewhere.example/f")
        if download(REDIRECTED) != GOOD:
            failures.append("a redirect to another HTTPS host was refused")
    finally:
        urllib.request.urlopen = real


def _check_sources(failures: list[str]) -> None:
    """Every piece has a second place to come from, and every source is HTTPS."""
    for entry in [*PACKAGES, *FILES]:
        if not entry.get("mirrors"):
            failures.append(f"{entry['name']}: no mirror")
        for source in [entry["url"], *entry.get("mirrors", [])]:
            if not source.startswith("https://"):
                failures.append(f"{entry['name']}: {source} is not HTTPS")


def self_test() -> int:
    """The fallback's arms, against a stand-in for the network: a host that
    hangs, one that answers with another file, one that has it. Nothing is
    downloaded."""
    failures: list[str] = []
    _check_fallback(failures)
    _check_redirects(failures)
    _check_sources(failures)
    for failure in failures:
        print(f"FAIL {failure}", file=sys.stderr)
    print(f"fetch --self-test: {len(failures)} failure(s)")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="verify only; download nothing")
    parser.add_argument("--self-test", action="store_true", help="the fallback's arms, offline; download nothing")
    args = parser.parse_args()
    if args.self_test:
        return self_test()

    VENDOR.mkdir(parents=True, exist_ok=True)
    problems: list[str] = []
    for package in PACKAGES:
        problems += fetch_package(package, args.check)
    for item in FILES:
        problems += fetch_file(item, args.check)
    if problems:
        for problem in problems:
            print(f"error: {problem}", file=sys.stderr)
        return 1
    print(f"clean: {len(PACKAGES)} packages and {len(FILES)} files in {VENDOR.relative_to(ROOT)}, each matching its pin")
    return 0


if __name__ == "__main__":
    sys.exit(main())
