#!/usr/bin/env python3
"""Check package invariants in addition to the v1 JSON Schemas."""

import hashlib
import json
import mimetypes
import re
import sys
import xml.etree.ElementTree as ET
from fractions import Fraction
from pathlib import Path


SAFE_PATH = re.compile(r"^(assets|slides)/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.-]+)*$")
MEDIA_TYPES = {".svg": "image/svg+xml", ".png": "image/png", ".json": "application/json"}


def validate(root: Path) -> list[str]:
    errors: list[str] = []
    try:
        manifest = json.loads((root / "theme.json").read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        return [f"theme.json: {exc}"]
    if manifest.get("schema_version") != "1.0.0":
        errors.append("unsupported schema_version")
    if manifest.get("metadata", {}).get("pack_kind") != "theme":
        errors.append("metadata.pack_kind must be theme")

    def unique(records, key, label):
        seen = set()
        for record in records:
            value = key(record)
            if value in seen:
                errors.append(f"duplicate {label}: {value}")
            seen.add(value)

    files = manifest.get("files", [])
    assets = manifest.get("assets", [])
    slides = manifest.get("slides", [])
    bindings = manifest.get("bindings", [])
    styles = manifest.get("styles", [])
    sequences = manifest.get("sequences", [])
    unique(files, lambda x: x["path"].casefold(), "file path")
    unique(assets, lambda x: x["id"], "asset ID")
    unique(slides, lambda x: x["id"], "slide ID")
    unique(bindings, lambda x: (x["surface"], x["role"]), "binding")
    unique(styles, lambda x: x["surface"], "surface style")
    unique(sequences, lambda x: (x["surface"], x["role"]), "sequence")
    file_paths = {record["path"] for record in files}
    asset_by_id = {record["id"]: record for record in assets}
    palette = manifest.get("palette", {})
    font_ids = set(manifest.get("typography", {}).get("fonts", []))
    style_surfaces = {style["surface"] for style in styles}
    if manifest.get("metadata", {}).get("origin_kind") == "generator" and not manifest["metadata"].get("generator_version"):
        errors.append("generator_version required for generated pack")

    for record in files:
        path = record["path"]
        if not SAFE_PATH.fullmatch(path) or any(part in (".", "..") for part in path.split("/")):
            errors.append(f"unsafe path: {path}")
            continue
        target = root / path
        if not target.is_file() or target.is_symlink() or any(p.is_symlink() for p in target.parents if p == root or root in p.parents):
            errors.append(f"missing, non-file, or symlink payload: {path}")
            continue
        digest = hashlib.sha256(target.read_bytes()).hexdigest()
        if digest != record["sha256"]:
            errors.append(f"SHA-256 mismatch: {path}")
        expected_type = MEDIA_TYPES.get(target.suffix.lower()) or mimetypes.guess_type(path)[0]
        if expected_type and record["media_type"] != expected_type:
            errors.append(f"media type mismatch: {path}")
        if target.suffix.lower() == ".png" and not target.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
            errors.append(f"invalid PNG signature: {path}")
        if target.suffix.lower() == ".svg":
            try:
                if ET.parse(target).getroot().tag != "{http://www.w3.org/2000/svg}svg":
                    errors.append(f"invalid SVG root: {path}")
            except ET.ParseError:
                errors.append(f"invalid SVG XML: {path}")

    actual = {p.relative_to(root).as_posix() for p in root.rglob("*") if (p.is_file() or p.is_symlink()) and p != root / "theme.json"}
    if actual != file_paths:
        errors.append(f"inventory mismatch: missing={sorted(file_paths - actual)}, extra={sorted(actual - file_paths)}")

    for asset in assets:
        if asset["path"] not in file_paths:
            errors.append(f"asset path absent from inventory: {asset['id']}")
        if asset["kind"] == "font" and asset["id"] not in manifest.get("typography", {}).get("fonts", []):
            errors.append(f"font absent from typography: {asset['id']}")
    for font_id in manifest.get("typography", {}).get("fonts", []):
        if asset_by_id.get(font_id, {}).get("kind") != "font":
            errors.append(f"font reference unresolved: {font_id}")
    for binding in bindings:
        asset = asset_by_id.get(binding["asset_id"])
        if not asset:
            errors.append(f"binding asset unresolved: {binding['asset_id']}")
        elif binding["role"] not in asset["role_tags"]:
            errors.append(f"binding role absent from asset tags: {binding['asset_id']}")
        if binding["surface"] not in style_surfaces:
            errors.append(f"binding surface lacks style: {binding['surface']}")
    binding_keys = {(binding["surface"], binding["role"]) for binding in bindings}
    for style in styles:
        for color_name in style["palette_roles"].values():
            if color_name not in palette:
                errors.append(f"style palette reference unresolved: {style['surface']}/{color_name}")
        for font_id in style["font_asset_ids"]:
            if font_id not in font_ids:
                errors.append(f"style font reference unresolved: {style['surface']}/{font_id}")
    for sequence in sequences:
        key = (sequence["surface"], sequence["role"])
        if key in binding_keys:
            errors.append(f"binding and sequence conflict: {key}")
        if sequence["surface"] not in style_surfaces:
            errors.append(f"sequence surface lacks style: {sequence['surface']}")
        for item in sequence["items"]:
            asset = asset_by_id.get(item["asset_id"])
            if not asset:
                errors.append(f"sequence asset unresolved: {item['asset_id']}")
            elif sequence["role"] not in asset["role_tags"]:
                errors.append(f"sequence role absent from asset tags: {item['asset_id']}")
            if asset and asset["kind"] == "video":
                technical = asset["technical"]
                rate = technical["frame_rate"]
                try:
                    native = Fraction(technical["duration_frames"] * rate["den"], rate["num"])
                    chosen = Fraction(item["duration"]["num"], item["duration"]["den"])
                    if chosen != native:
                        errors.append(f"video sequence duration differs from native duration: {item['asset_id']}")
                except (KeyError, TypeError, ZeroDivisionError):
                    errors.append(f"invalid video timing: {item['asset_id']}")

    used_sidecars = set()
    for slide in slides:
        sidecar_path = slide["sidecar_path"]
        image = asset_by_id.get(slide["image_asset_id"])
        if not SAFE_PATH.fullmatch(sidecar_path) or ".." in sidecar_path.split("/"):
            errors.append(f"unsafe slide sidecar path: {sidecar_path}")
            continue
        if sidecar_path in used_sidecars:
            errors.append(f"duplicate slide sidecar: {sidecar_path}")
        used_sidecars.add(sidecar_path)
        if sidecar_path not in file_paths:
            errors.append(f"slide sidecar absent from inventory: {sidecar_path}")
        if not image or image.get("kind") != "raster" or not image["path"].startswith("slides/") or not image["path"].endswith(".png") or sidecar_path != image["path"][:-4] + ".json":
            errors.append(f"slide PNG and sidecar mismatch: {slide['id']}")
        try:
            sidecar = json.loads((root / sidecar_path).read_text(encoding="utf-8"))
            if sidecar.get("id") != slide["id"] or sidecar.get("image_asset_id") != slide["image_asset_id"]:
                errors.append(f"slide sidecar reference mismatch: {slide['id']}")
            audio_id = sidecar.get("audio_asset_id")
            if audio_id and asset_by_id.get(audio_id, {}).get("kind") != "audio":
                errors.append(f"slide audio unresolved: {slide['id']}")
        except (OSError, ValueError) as exc:
            errors.append(f"slide sidecar unreadable: {sidecar_path}: {exc}")
    aesthetic_path = manifest.get("aesthetic_path")
    if aesthetic_path:
        if aesthetic_path != "slides/aesthetic.json" or aesthetic_path not in file_paths:
            errors.append("aesthetic_path must reference inventoried slides/aesthetic.json")
        else:
            try:
                json.loads((root / aesthetic_path).read_text(encoding="utf-8"))
            except (OSError, ValueError) as exc:
                errors.append(f"aesthetic file unreadable: {exc}")
    return errors


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("usage: validate.py PACK_DIRECTORY")
    findings = validate(Path(sys.argv[1]))
    for finding in findings:
        print(finding, file=sys.stderr)
    sys.exit(1 if findings else 0)
