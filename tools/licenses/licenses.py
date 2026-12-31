#!/usr/bin/env python3
"""Collects the license texts of what the app carries, for its Licenses page.

    python3 tools/licenses/licenses.py          # writes crates/playback/pm-display/assets/licenses.txt
    python3 tools/licenses/licenses.py --check  # fails when that file is not up to date

It asks cargo which libraries the app links on each platform, and takes the license files from
their packages. A library that offers a choice of licenses is used under the first of CHOICE that
it offers. A package without a license file gets the standard text with its authors. What is not
a cargo package is added by hand in `carried`: the sound bank, the font, the code of others inside
SDL and SDL_ttf, and the runtime libraries of the compilers.

The file is a list of parts, each a line of names, an empty line, and a text, with SEPARATOR
between the parts. It names no versions, so most dependency updates leave it as it is.
It needs Python 3.8 and cargo, and downloads the packages of all platforms.
"""

import hashlib
import html
import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "crates/playback/pm-display/assets/licenses.txt"
SEPARATOR = "\n\n%%\n\n"
# The app's crate on each target, always with the feature `midi`, as the releases build it.
APPS = [
    ("pm-machine-android", "aarch64-linux-android"), ("pm-machine-android", "armv7-linux-androideabi"),
    ("pm-machine-ios", "aarch64-apple-ios"),
    ("pianomachine", "aarch64-apple-darwin"), ("pianomachine", "x86_64-apple-darwin"),
    ("pianomachine", "x86_64-pc-windows-msvc"), ("pianomachine", "x86_64-unknown-linux-gnu"),
]
CHOICE = ["MIT", "MIT-0", "ISC", "Zlib", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "Apache-2.0"]
# Words that only the text of that license has. A file is recognized by them.
WORDS = {
    "MIT": "Permission is hereby granted, free of charge, to any person obtaining a copy",
    "MIT-0": "Permission is hereby granted, free of charge, to any person obtaining a copy",
    "ISC": "Permission to use, copy, modify, and/or distribute this software for any purpose",
    "Zlib": "This software is provided 'as-is', without any express or implied",
    "BSL-1.0": "Boost Software License - Version 1.0",
    "Apache-2.0": "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
    "Unlicense": "This is free and unencumbered software released into the public domain",
    "BSD": "Redistribution and use in source and binary forms, with or without",
    "CC0-1.0": "CC0 1.0 Universal",
    "MPL-2.0": "Mozilla Public License Version 2.0",
    "GPL": "GNU GENERAL PUBLIC LICENSE",
}
MIT = """MIT License

Copyright (c) {authors}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def flat(text):
    return re.sub(r"\s+", " ", text).strip()


def tidy(text):
    """A text without needless spaces, so that the same text from two packages is one part."""
    lines = text.lstrip("\ufeff").replace("\f", "").splitlines()
    return re.sub(r"\n{3,}", "\n\n", "\n".join(line.rstrip().expandtabs() for line in lines)).strip("\n")


def read(path):
    return tidy(path.read_text(encoding="utf-8", errors="replace"))


def between(path, start, end):
    """The notice inside a source file, from the words `start` to the words `end`, both included.
    It fails when they are not there, so that a new version of the source is looked at again."""
    text = path.read_text(encoding="utf-8", errors="replace")
    at = text.find(start)
    stop = text.find(end, at) if at >= 0 else -1
    if stop < 0:
        raise SystemExit(f"{path}: the notice from {start!r} to {end!r} is gone; look at it again")
    # The signs of a comment, and the indent the notice has inside it.
    lines = [re.sub(r"^\s?\*(?!\*)\s?", "", line) for line in text[at:stop + len(end)].splitlines()]
    indents = [len(line) - len(line.lstrip()) for line in lines[1:] if line.strip()]
    cut = min(indents, default=0)
    return tidy("\n".join([lines[0]] + [line[cut:] if line.strip() else "" for line in lines[1:]]))


def linked():
    """The packages of others that the app links, without those that only build or test, and the
    packages with the C sources of SDL and SDL_ttf, which their crates compile while they build."""
    found, sources = {}, {}
    for app, target in APPS:
        # The tree says what this app links; the metadata, of the whole workspace, where it is.
        tree = subprocess.check_output(
            ["cargo", "tree", "--locked", "--package", app, "--features", f"{app}/midi", "--target", target,
             "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}|{f}"], cwd=ROOT, text=True)
        data = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target], cwd=ROOT))
        packages = {(p["name"], p["version"]): p for p in data["packages"]}
        sources.update({p["name"]: p for p in data["packages"] if p["name"] in ("sdl3-src", "sdl3-ttf-src")})
        for line in tree.splitlines():
            label, _, features = line.partition("|")
            name, version = label.split()[:2]
            package = packages[name, version[1:]]
            if package["source"]:
                found[name, version] = dict(package, features_on=features.replace(" (*)", "").split(","))
    return [found[key] for key in sorted(found)], sources


def folder_of(package):
    return Path(package["manifest_path"]).parent


def files_of(package):
    names = re.compile(r"(un)?licen[sc]e|copying|copyright|notice", re.IGNORECASE)
    folder = folder_of(package)
    while True:
        found = [p for p in sorted(folder.iterdir()) if p.is_file() and names.match(p.name) and p.suffix != ".rs"]
        # A package of a git repository may keep its license at the repository's root.
        root = folder.parent.parent.name == "checkouts"
        if found or root or not package["source"].startswith("git+"):
            return [read(p) for p in found]
        folder = folder.parent


def texts_of(package, spare):
    """The texts that go with this package. `spare` has texts of other packages, by license."""
    expression = (package["license"] or "").replace("/", " OR ")
    files = files_of(package)
    if "AND" in expression:
        if not files:
            raise SystemExit(f"{package['name']} has several licenses, but no license file")
        return files
    offered = [name.strip(" ()").split(" WITH ")[0] for name in expression.split(" OR ")]
    chosen = next((name for name in CHOICE if name in offered), offered[0])
    if not files:
        return [standard(package, chosen, spare)]
    if chosen in WORDS:
        matching = [text for text in files if WORDS[chosen] in flat(text)]
        # A file for each license: take the chosen one, with any notice.
        if matching and len(offered) > 1:
            return matching + [t for t in files if not any(words in flat(t) for words in WORDS.values())
                               and "copyright" in t.lower()]
        if chosen == "MIT" and not matching:
            return files + [standard(package, chosen, spare)]
    return files


def standard(package, name, spare):
    if name == "MIT":
        # Such as "the objc2 authors", for all packages of that repository.
        project = re.match(r"https://[^/]+/[^/]+/([^/]+?)(\.git)?(/|$)", package["repository"] or "")
        authors = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
        return MIT.format(authors=authors or f"the {project.group(1) if project else package['name']} authors")
    if name not in spare:
        raise SystemExit(f"{package['name']} has no license file, and there is no text for {name!r}")
    return spare[name]


def carried(packages, sources, add, spare):
    """What the app carries that is no cargo package."""
    add("PianoMachine", read(ROOT / "LICENSE"))
    add("GeneralUser GS (sound bank)", read(ROOT / "crates/playback/pm-bank/assets/LICENSE-GeneralUser-GS.txt"))

    # The phones' font is downloaded when their packages are built, so its license is kept here.
    font = Path(__file__).with_name("DejaVuSans-LICENSE.txt")
    pinned = re.search(r'FONT_LIC_DIGEST="(\w+)"', (ROOT / "tools/port/font.sh").read_text(encoding="utf-8"))
    if not pinned or hashlib.sha256(font.read_bytes()).hexdigest() != pinned.group(1):
        raise SystemExit(f"{font.name} is not the license of the font that tools/port/font.sh pins")
    add("DejaVu Sans (font)", read(font))

    sdl, ttf = folder_of(sources["sdl3-src"]) / "SDL", folder_of(sources["sdl3-ttf-src"]) / "SDL_ttf"
    src = sdl / "src"
    add("SDL", read(sdl / "LICENSE.txt"))
    # HIDAPI offers the GPL, this one, and one of its own.
    add("HIDAPI (in SDL)", read(src / "hidapi/LICENSE-bsd.txt"))
    add("yuv2rgb (in SDL)", read(src / "video/yuv2rgb/LICENSE"))
    add("SDL_gfx rotation (in SDL)",
        between(src / "video/SDL_rotate.c", "Copyright (C) 2001-2011  Andreas Schiffler", "distribution."))
    add("qsort by Gareth McCaughan (in SDL)",
        between(src / "stdlib/SDL_qsort.c", "Copyright (c) 1998-2021 Gareth McCaughan", "distribution."))
    add("Math functions by Sun Microsystems (in SDL)",
        between(src / "libm/e_exp.c", "Copyright (C) 1993 by Sun Microsystems", "is preserved."))
    add("miniz (in SDL)", between(src / "video/miniz.h", WORDS["Unlicense"], "<http://unlicense.org/>"))
    for path in (src / "video/stb_image.h", ttf / "src/stb_rect_pack.h"):
        add("stb (in SDL and SDL_ttf)", between(path, "MIT License\nCopyright (c) 2017 Sean Barrett", "\nSOFTWARE."))
    # In the Linux builds.
    add("Key symbol table of X.Org (in SDL)",
        between(src / "events/imKStoUCS.c", "Copyright (C) 2003-2006,2008 Jamey Sharp", "DEALINGS IN THE SOFTWARE."))
    add("XSETTINGS client (in SDL)",
        between(src / "video/x11/xsettings-client.c", "Copyright © 2001, 2007 Red Hat, Inc.", "OF THIS SOFTWARE."))
    add("EDID parser (in SDL)",
        between(src / "video/x11/edid-parse.c", "Copyright 2007 Red Hat, Inc.", "DEALINGS IN THE SOFTWARE."))
    add("xdg-user-dirs (in SDL)",
        between(src / "filesystem/unix/SDL_sysfilesystem.c", "Copyright (c) 2007 Red Hat, Inc.", "\n  SOFTWARE."))
    add("Wayland protocols (in SDL)", wayland(sdl / "wayland-protocols"))

    without = {"no-sdlttf-harfbuzz", "no-sdlttf-plutosvg"}
    if any(p["name"] == "sdl3-ttf-sys" and not without <= set(p["features_on"]) for p in packages):
        raise SystemExit("SDL_ttf is built with HarfBuzz or PlutoSVG now: add their licenses")
    freetype = ttf / "external/freetype"
    add("SDL_ttf", read(ttf / "LICENSE.txt"))
    # FreeType offers the GPL too. Its own license asks for this sentence.
    add("FreeType", "Portions of this software are copyright © 1996-2023 The FreeType Project "
        "(www.freetype.org). All rights reserved.\n\n" + read(freetype / "docs/FTL.TXT"))
    add("FreeType's PCF driver",
        between(freetype / "src/pcf/README", "Copyright (C) 2000 by Francesco", "DEALINGS IN THE SOFTWARE."))
    # Two notices, one under the other.
    bdf = between(freetype / "src/bdf/README", "Copyright (C) 2001-2002 by Francesco", "Credits")
    add("FreeType's BDF driver", bdf[:-len("Credits")].rstrip())
    add("zlib (in FreeType)",
        between(freetype / "src/gzip/zlib.h", "Copyright (C) 1995-2023 Jean-loup Gailly", "madler@alumni.caltech.edu"))

    add("Rust standard library", MIT.format(authors="The Rust Project Contributors"))
    # The Android app's shell is Kotlin, and its libSDL3.so has the C++ library of the NDK.
    add("Kotlin standard library", spare["Apache-2.0"])
    llvm = next(folder_of(p) for p in packages if p["name"] == "linux-raw-sys")
    add("LLVM C++ library (on Android)", read(llvm / "LICENSE-Apache-2.0_WITH_LLVM-exception"))


def wayland(folder):
    """The copyright lines of the protocols SDL has, and the licenses they share."""
    lines, bodies = [], {}
    for path in sorted(folder.glob("*.xml")):
        for notice in re.findall(r"<copyright>(.*?)</copyright>", path.read_text(encoding="utf-8"), re.DOTALL):
            notice = html.unescape(notice)
            at = notice.index("Permission ")
            lines += [flat(line) for line in notice[:at].splitlines() if line.strip()]
            body = notice[at:]
            bodies.setdefault(flat(body).lower(), tidy("\n".join(line.strip() for line in body.splitlines())))
    return "\n".join(dict.fromkeys(lines)) + "\n\n" + "\n\n".join(bodies.values())


def generate():
    packages, sources = linked()
    spare = {}
    for package in packages:
        for text in files_of(package):
            for name, words in WORDS.items():
                # Only a text that names no one in particular fits another package.
                if words in flat(text) and name in ("Apache-2.0", "Unlicense", "BSL-1.0") and name not in spare:
                    spare[name] = text
    names, texts = defaultdict(list), {}

    def add(name, text):
        if WORDS["GPL"] in flat(text):
            raise SystemExit(f"the text for {name} is the GPL: look at it")
        texts.setdefault(flat(text), text)
        if name not in names[flat(text)]:
            names[flat(text)].append(name)

    carried(packages, sources, add, spare)
    for package in packages:
        for text in texts_of(package, spare):
            if WORDS["MPL-2.0"] in flat(text):
                # It asks to say where the source is.
                text = f"The source code of {package['name']} is at https://crates.io/crates/{package['name']}\n\n{text}"
            add(package["name"], text)
    first = flat(read(ROOT / "LICENSE"))
    parts = sorted(names, key=lambda key: (key != first, [name.lower() for name in names[key]]))
    return SEPARATOR.join(", ".join(names[key]) + "\n\n" + texts[key] for key in parts) + "\n"


def main():
    result = generate()
    if "--check" not in sys.argv[1:]:
        OUTPUT.write_bytes(result.encode())
        print(f"{OUTPUT.relative_to(ROOT)}: {len(result.split(SEPARATOR))} texts, {len(result) // 1024} KB")
    elif not OUTPUT.exists() or OUTPUT.read_bytes() != result.encode():
        raise SystemExit(f"{OUTPUT.relative_to(ROOT)} is not up to date. Run: python3 tools/licenses/licenses.py")


if __name__ == "__main__":
    main()
