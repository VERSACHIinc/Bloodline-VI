"""Build Bloodline VI: uv run package.py (needs rustc with the x86_64-pc-windows-msvc target)."""

import hashlib
import io
import os
import re
import json
import subprocess
from pathlib import Path
from urllib.request import urlopen
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

VERSION = "1.1.0"
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DIST = ROOT / "dist"
BUILD = DIST / "build"
GAME_BUILD = 1794606036
TABLE = f"shvi/natives/{GAME_BUILD}.json"
SHVI = "https://github.com/modpapi/scripthook-vi"
GORE = "BotzillaX/GTA-6-Better-Gore"
REV = "6465f0969c03b82d2aff2493123e7b4d839bac88"
HOOK_URL = f"{SHVI}/releases/download/v0.6.0/scripthook-vi-0.6.0-mods-folder.zip"
GORE_URL = f"https://raw.githubusercontent.com/{GORE}/{REV}/src/better_gore.cpp"
SDK = "https://raw.githubusercontent.com/modpapi/scripthook-vi/v0.6.0/sdk/include/shvi"
HEADERS = {
    "shvi.h": "fd0f0a6c94a08aeef6a3d9b93606b753c82522a2cd5f56fb0d992f28668eb7d2",
    "shvi.hpp": "38f7fb6d58ec0b6fd591774f9b1ffdfe0aa018a63ddbe8e0c68f589424071192",
    "platform.h": "34d880413003a847993aedb693cd404d8ca0c119c68ca87b06a7f9f3bc18f37b",
    "version.h": "7b4d945d8fe32752ce1ca9f3cf72a1b2c74f25fa2921bf3deefbe83e0d37d8de",
    "natives_full.hpp": "efd35c418eb54afc7fabf05a47b770b36ebe3e34bdae31d90670d3b888ba526f",
}
RUNTIME = "llvm-mingw-20260616-ucrt-ubuntu-22.04-x86_64"
RUNTIME_URL = f"https://github.com/mstorsjo/llvm-mingw/releases/download/20260616/{RUNTIME}.tar.xz"
RUNTIME_SHA = "534b92e067b22a6b4441f48ae9240a3341b17825d04d577eab0cf85c44b4deda"
HOOK_SHA = "a069006a3162150a7f10bdb9324ec57fc72ddf75387958ffce52fa6a16082d07"
GORE_SHA = "bef855ce6412ee4fb1f3c0c4f371d57fef89c086f3cd311b78b71684c3102c09"


def download(name, url, sha256):
    path = BUILD / name
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists():
        data = path.read_bytes()
    else:
        with urlopen(url, timeout=120) as response:
            data = response.read()
    if hashlib.sha256(data).hexdigest() != sha256:
        raise ValueError(f"SHA-256 mismatch for {name}")
    if not path.exists():
        path.write_bytes(data)
    return data


def runtime():
    download(f"{RUNTIME}.tar.xz", RUNTIME_URL, RUNTIME_SHA)
    root = BUILD / RUNTIME
    if not (root / ".ready").exists():
        subprocess.run(["tar", "-xf", f"{RUNTIME}.tar.xz"], cwd=BUILD, check=True)
        (root / ".ready").touch()
    return root


def native_table(source, limbs, default, full):
    calls = re.findall(r'native!\(\s*"(\w+)"\s*\)', source)
    if not calls or len(calls) != source.count("native!("):
        raise ValueError("Cannot identify all native calls in blood.rs")
    names = set(calls)
    names.update(re.findall(r"\bN::([A-Z_0-9]+)\(", limbs))
    names.update(
        {
            "GET_CLOCK_HOURS",
            "GET_CLOCK_MINUTES",
            "GET_GAME_TIMER",
            "GET_FRAME_COUNT",
            "GET_PLAYER_INDEX",
            "IS_SCREEN_FADED_IN",
            "GET_FRAME_TIME",
            "PAUSE_CLOCK",
            "GET_MAX_WANTED_LEVEL",
        }
    )
    table = json.loads(default)
    extra = json.loads(full)
    if table["build"] != extra["build"] or table["build"]["pe_timestamp"] != GAME_BUILD:
        raise ValueError("Wrong GTA VI build")
    entries = extra["natives"] | table["natives"]
    missing = sorted(n for n in names if n not in entries or entries[n].get("deny"))
    if missing:
        raise ValueError(f"Missing or unavailable natives: {missing}")
    for name in sorted(names):
        table["natives"].setdefault(name, entries[name])
    return json.dumps(table, indent=2)


def limb_source():
    source = download(
        "better_gore.cpp",
        GORE_URL,
        "bef855ce6412ee4fb1f3c0c4f371d57fef89c086f3cd311b78b71684c3102c09",
    ).decode("utf-8")
    start = source.index("void ReadIni(")
    lines = source.index("    std::string line;", start)
    source = (
        source[:start]
        + "void ReadIni() {\n    std::istringstream f(active_profile);\n"
        + source[lines:]
    )
    start = source.index("    char dir[1024]", source.index("void ScriptMain(void*)"))
    end = source.index("    if (!g_set.enabled)", start)
    source = source[:start] + "    ReadIni();\n" + source[end:]
    old = "return a->script_register(SHVI_THIS_MODULE, ScriptMain, nullptr);"
    if source.count(old) != 1:
        raise ValueError("Unexpected upstream entry point")
    source = source.replace(old, "return bloodline_start(a, SHVI_THIS_MODULE);")
    changes = {
        "g_blastAttach = imm;": "g_blastAttach = imm;\n    apply_sections(hit);",
        "    RestoreBlastAttach();": "    restore_sections();\n    RestoreBlastAttach();",
        "const auto wantGain = static_cast<std::int32_t>(base * factor + 0.5f);": "const bool maximum = u->use == kGun && base >= 0 && active_level == 3;\n"
        "            const auto wantGain = visual_gain(base, factor, maximum);",
        "if (u->use == kBoom && g_set.boomChance != 1.0f) {": "if (maximum || (u->use == kBoom && g_set.boomChance != 1.0f)) {",
        "const float want = chance * g_set.boomChance > 1.0f ? 1.0f : chance * g_set.boomChance;": "const float want = visual_chance(chance, g_set.boomChance, maximum);",
        "int tables = 0, scaledNow = 0;": "int tables = 0, scaledNow = 0, regular = 0;",
        "const float factor = u->use == kBoom ?": "if (u->use == kGun) ++regular;\n        const float factor = u->use == kBoom ?",
        "if (dump || scaledNow)": 'if (dump || scaledNow) Log("regular hit tables: %d", regular);\n    if (dump || scaledNow)',
    }
    for pattern, replacement in changes.items():
        if source.count(pattern) != 1:
            raise ValueError(f"Unexpected gore source: {pattern}")
        source = source.replace(pattern, replacement)
    live = {
        "if (!known) g_scaled.push_back({at, original, want});": "if (!known) g_scaled.push_back({at, original, want});\n    else known->ours = want;",
        "else if (u->use == kBoom && g_set.boomRange != 1.0f) scaledNow += Keep(s, Bits(limit * g_set.boomRange));": "else if (u->use == kBoom) scaledNow += Keep(s, Bits(limit * g_set.boomRange));",
        "if (maximum || (u->use == kBoom && g_set.boomChance != 1.0f)) {": "if (u->use == kBoom || u->use == kGun) {",
        "const float want = visual_chance(chance, g_set.boomChance, maximum);": "const float want = visual_chance(chance, u->use == kBoom ? g_set.boomChance : 1.0f, maximum);",
    }
    for pattern, replacement in live.items():
        if source.count(pattern) != 1:
            raise ValueError(f"Unexpected gore source: {pattern}")
        source = source.replace(pattern, replacement)
    return source.replace("better-gore: %s", "Bloodline VI: %s").replace(
        "better-gore.ini", "Bloodline.profile.ini"
    )


def build_plugin(root):
    for name, digest in HEADERS.items():
        download(f"shvi/{name}", f"{SDK}/{name}", digest)
    (BUILD / "limbs.inc").write_text(limb_source(), encoding="utf-8")
    subprocess.run(
        [
            "rustc", "--edition=2024", "--target=x86_64-pc-windows-msvc", "--crate-type=staticlib",
            "-Clto=fat", "-Cpanic=abort", "-Copt-level=s", "-Ccodegen-units=1",
            HERE / "blood.rs", "-o", BUILD / "blood.lib",
        ],
        cwd=HERE,
        check=True,
    )
    include = root / "generic-w64-mingw32/include"
    subprocess.run(
        [
            root / "bin/clang++", "--target=x86_64-w64-windows-gnu", "-std=c++20", "-O2",
            "-DNOMINMAX", "-DWIN32_LEAN_AND_MEAN", '-DMOD_VERSION="0.16.1"', "-nostdinc++",
            "-isystem", include / "c++/v1", "-isystem", include, "-I", BUILD,
            "-c", HERE / "plugin.cpp", "-o", "plugin.obj",
        ],
        cwd=BUILD,
        check=True,
    )
    rust = Path(subprocess.check_output(["rustc", "--print", "target-libdir"], text=True).strip())
    lib = root / "x86_64-w64-mingw32/lib"
    subprocess.run(
        [
            rust.parent / "bin/rust-lld", "-flavor", "gnu", "-m", "i386pep", "-shared",
            "--no-insert-timestamp", "--gc-sections", "--exclude-all-symbols", "-s",
            "-o", "Bloodline.asi", "-L", lib, lib / "dllcrt2.o", lib / "crtbegin.o",
            "plugin.obj", "blood.lib", lib / "libc++.a", lib / "libc++abi.a",
            lib / "libunwind.a", lib / "libwinpthread.a", "-lmingw32",
            root / "lib/clang/22/lib/windows/libclang_rt.builtins-x86_64.a",
            "-lmoldname", "-lmingwex", "-lmsvcrt", "-lkernel32", "-ladvapi32", "-luser32",
            lib / "crtend.o",
        ],
        cwd=BUILD,
        check=True,
    )
    plugin = BUILD / "Bloodline.asi"
    info = subprocess.check_output([root / "bin/llvm-objdump", "-p", plugin], text=True)
    imports = re.findall(r"DLL Name:\s*(\S+)", info)
    if not imports or any(
        not name.lower().startswith("api-ms-win-crt-") and name.lower() != "kernel32.dll"
        for name in imports
    ):
        raise ValueError(f"Unexpected runtime dependencies: {imports}")
    if not all(name in info for name in ("shvi_plugin_load", "shvi_plugin_unload")):
        raise ValueError("ScriptHook entry points missing")
    return plugin.read_bytes()


def main():
    root = runtime()
    plugin = build_plugin(root)
    source = (HERE / "blood.rs").read_text(encoding="utf-8")
    hook = download("shvi.zip", HOOK_URL, HOOK_SHA)
    with ZipFile(io.BytesIO(hook)) as upstream:
        default = upstream.read(f"mods/{TABLE}")
        full = upstream.read("extras/native_table_full.json")
        table = native_table(source, (BUILD / "limbs.inc").read_text(), default, full)
        files = {
            f"optional/ScriptHook-VI-0.6.0/mods/{TABLE}": table,
            "mods/shvi/plugins/Bloodline.asi": plugin,
            "LICENSE.txt": (ROOT / "LICENSE.txt").read_bytes(),
            "Attribution.txt": (ROOT / "Attribution.txt").read_bytes(),
            "README.txt": (ROOT / "INSTALL.txt").read_bytes(),
            "licenses/LLVM.txt": (root / "LICENSE.TXT").read_bytes(),
        }
    for notice in (root / "x86_64-w64-mingw32/share/mingw32").glob("COPYING*"):
        files[f"licenses/{notice.name}"] = notice.read_bytes()
    output = DIST / f"Bloodline-VI-{VERSION}.zip"
    with ZipFile(output, "w") as archive:
        for name, data in files.items():
            archive.writestr(ZipInfo(f"Bloodline-VI/{name}"), data, ZIP_DEFLATED)
    print(hashlib.sha256(output.read_bytes()).hexdigest(), output)


if __name__ == "__main__":
    main()
