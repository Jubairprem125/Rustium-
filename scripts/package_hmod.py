#!/usr/bin/env python3
"""Validate and package Rustium native `.hmod` bundle for Creeper Launcher v1.0.2."""

from __future__ import annotations

import json
import pathlib
import re
import sys
import tomllib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
HEX40 = re.compile(r"^[0-9a-f]{40}$")
MOD_ID_RE = re.compile(r"^[a-z0-9_]{1,64}$")
ALLOWED_MIXIN_KINDS = {
    "HEAD",
    "RETURN",
    "OVERWRITE",
    "BEFORE_CALL",
    "AFTER_CALL",
    "AFTER_ASSIGN",
    "MODIFY_ARG",
    "MODIFY_ARGS",
    "MODIFY_CONSTANT",
    "MODIFY_VARIABLE",
    "MODIFY_EXPRESSION_VALUE",
    "WRAP_OPERATION",
}


def fail(msg: str) -> None:
    print(f"ERROR: {msg}", file=sys.stderr)
    raise SystemExit(1)


def strip_comments_and_strings(src: str) -> str:
    out: list[str] = []
    i = 0
    n = len(src)
    while i < n:
        if src[i : i + 2] == "//":
            while i < n and src[i] != "\n":
                i += 1
        elif src[i : i + 2] == "/*":
            i += 2
            while i < n and src[i : i + 2] != "*/":
                i += 1
            i += 2
        elif src[i] == '"':
            i += 1
            while i < n:
                if src[i] == "\\":
                    i += 2
                elif src[i] == '"':
                    i += 1
                    break
                else:
                    i += 1
            out.append('""')
        else:
            out.append(src[i])
            i += 1
    return "".join(out)


def check_delims(path: pathlib.Path, raw: str) -> None:
    cleaned = strip_comments_and_strings(raw)
    stack: list[str] = []
    pairs = {")": "(", "]": "[", "}": "{"}
    for ch in cleaned:
        if ch in "([{":
            stack.append(ch)
        elif ch in ")]}":
            if not stack or stack[-1] != pairs[ch]:
                fail(f"{path.name}: unbalanced delimiter {ch!r}")
            stack.pop()
    if stack:
        fail(f"{path.name}: unclosed delimiters {stack}")


def validate_and_build() -> pathlib.Path:
    tdir = ROOT / "creeper-launcher"
    hmod_toml = tdir / "horizon-mod.toml"
    native_json = tdir / "horizon-native.json"
    for p in (hmod_toml, native_json):
        if not p.is_file():
            fail(f"missing {p.relative_to(ROOT)}")

    hmod = tomllib.loads(hmod_toml.read_text(encoding="utf-8"))
    allowed_legacy = {
        "id",
        "name",
        "version",
        "description",
        "authors",
        "api",
        "side",
        "capabilities",
        "namespaces",
        "experimental",
    }
    unknown = set(hmod) - allowed_legacy
    if unknown:
        fail(f"horizon-mod.toml has keys rejected by Creeper Launcher v1.0.2: {sorted(unknown)}")
    mod_id = hmod.get("id", "")
    if not MOD_ID_RE.match(mod_id):
        fail(f"invalid mod id {mod_id!r}")
    if hmod.get("api") != "0.2" or "registries" not in hmod.get("capabilities", []):
        fail("horizon-mod.toml must specify api='0.2' and capabilities=['registries']")

    native = json.loads(native_json.read_text(encoding="utf-8"))
    allowed_native = {"schema", "id", "version", "game", "horizon", "mixins", "hooks", "permissions"}
    if set(native) - allowed_native:
        fail(f"unknown horizon-native.json keys: {sorted(set(native) - allowed_native)}")
    if (
        native.get("schema") != 1
        or native.get("id") != mod_id
        or native.get("version") != hmod.get("version")
        or not HEX40.match(native.get("horizon", ""))
        or not HEX40.match(native.get("mixins", ""))
        or not native.get("hooks")
    ):
        fail("invalid horizon-native.json fields")

    mixin_dir = tdir / "mixins" / mod_id
    mixin = tomllib.loads((mixin_dir / "horizon-mixin.toml").read_text(encoding="utf-8"))
    if (
        mixin.get("mod", {}).get("id") != mod_id
        or mixin.get("mod", {}).get("version") != hmod.get("version")
        or mixin.get("compatibility", {}).get("horizon_revision") != native.get("horizon")
    ):
        fail("horizon-mixin.toml identity/horizon_revision mismatch")

    module_texts: dict[str, str] = {}
    for mod_entry in mixin.get("module", []):
        src = mixin_dir / mod_entry["source"]
        if not src.is_file():
            fail(f"missing module {src.relative_to(ROOT)}")
        mtext = src.read_text(encoding="utf-8")
        if re.search(r"\bunsafe\b", mtext):
            fail(f"{mod_entry['id']}: contains word 'unsafe'")
        if re.search(r"^\s*#\[cfg", mtext, re.M):
            fail(f"{mod_entry['id']}: contains #[cfg]")
        check_delims(src, mtext)
        module_texts[mod_entry["name"]] = mtext

    seen_ids: set[str] = set()
    for inj in mixin.get("injection", []):
        rid = inj.get("id", "")
        if not rid or rid in seen_ids:
            fail(f"empty or duplicate injection id {rid!r}")
        seen_ids.add(rid)
        if inj.get("kind") not in ALLOWED_MIXIN_KINDS:
            fail(f"{rid}: invalid kind {inj.get('kind')!r}")
        hp = mixin_dir / inj.get("helper", "")
        if not hp.is_file():
            fail(f"{rid}: missing helper {hp.relative_to(ROOT)}")
        htext = hp.read_text(encoding="utf-8")
        if re.search(r"^\s*use\s+", htext, re.M):
            fail(f"{rid}: helper must not contain `use`")
        if re.search(r"^\s*#\[", htext, re.M):
            fail(f"{rid}: helper must not contain attributes")
        if re.search(r"\bunsafe\b", htext):
            fail(f"{rid}: helper must be safe")
        fns = re.findall(r"^\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(", htext, re.M)
        if len(fns) != 1:
            fail(f"{rid}: helper must define exactly 1 fn, got {fns}")
        if re.search(r"^\s*pub(?:\([^)]*\))?\s+fn\s+", htext, re.M):
            fail(f"{rid}: helper fn must be private")
        check_delims(hp, htext)

        # Check binding param match
        m = re.search(r"fn\s+[a-zA-Z0-9_]+\s*\((.*?)\)\s*(?:->\s*[^{]+)?\{", htext, re.S)
        if not m:
            fail(f"{rid}: cannot parse helper fn signature")
        params_raw = m.group(1).strip()
        parsed = []
        if params_raw:
            depth = 0
            cur = []
            for ch in params_raw:
                if ch in "<([":
                    depth += 1
                elif ch in ">)]":
                    depth -= 1
                if ch == "," and depth == 0:
                    tok = "".join(cur).strip()
                    if tok:
                        parsed.append(tok)
                    cur = []
                else:
                    cur.append(ch)
            tok = "".join(cur).strip()
            if tok:
                parsed.append(tok)
        got = [(p.split(":", 1)[0].strip(), re.sub(r"\s+", " ", p.split(":", 1)[1].strip())) for p in parsed]
        exp = [(b["name"], re.sub(r"\s+", " ", b["ty"].strip())) for b in inj["bindings"]]
        if got != exp:
            fail(f"{rid}: binding mismatch: {got} != {exp}")

    # Strict Creeper Launcher Bundle::read allowlist
    files: list[tuple[str, pathlib.Path]] = [
        ("horizon-mod.toml", hmod_toml),
        ("horizon-native.json", native_json),
    ]
    prefix = f"mixins/{mod_id}/"
    for entry in sorted(tdir.rglob("*"), key=lambda p: p.as_posix()):
        if entry.is_symlink():
            fail(f"symlink not allowed: {entry}")
        if not entry.is_file():
            continue
        rel = entry.relative_to(tdir).as_posix()
        if rel in {"horizon-mod.toml", "horizon-native.json"}:
            continue
        if not rel.startswith(prefix) or not (rel.endswith(".rs") or rel.endswith(".toml")):
            # Allow own-namespace content assets (e.g. assets/rustium/icon.jpg or icon.png)
            # per Creeper Launcher `horizon_mods::content::check_path`.
            parts = rel.split("/")
            if (
                len(parts) >= 3
                and parts[0] == "assets"
                and parts[1] == mod_id
                and all(re.fullmatch(r"[a-z0-9_.-]+", seg) and seg not in {".", ".."} for seg in parts[2:])
            ):
                files.append((rel, entry))
                continue
            fail(f"disallowed archive entry: {rel}")
        files.append((rel, entry))

    DIST.mkdir(parents=True, exist_ok=True)
    out = DIST / f"{mod_id}-creeper-launcher-{hmod['version']}.hmod"
    if out.exists():
        out.unlink()
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for rel, path in sorted(files, key=lambda x: x[0]):
            info = zipfile.ZipInfo(rel, date_time=(2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            zf.writestr(info, path.read_bytes())

    print(f"OK: {out.relative_to(ROOT)} ({out.stat().st_size} bytes, {len(files)} files)")
    for rel, _ in sorted(files, key=lambda x: x[0]):
        print(f"  - {rel}")
    return out


if __name__ == "__main__":
    validate_and_build()
