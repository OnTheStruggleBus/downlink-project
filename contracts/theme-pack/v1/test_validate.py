"""Contract checks for failures that previously looked like valid packs."""

import hashlib
import importlib.util
import json
import shutil
import tempfile
import unittest
from pathlib import Path


CONTRACT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("theme_validate", CONTRACT / "validate.py")
validator = importlib.util.module_from_spec(spec)
spec.loader.exec_module(validator)


class ThemePackValidationTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name) / "pack"
        shutil.copytree(CONTRACT / "examples/minimal", self.root)
        self.manifest = json.loads((self.root / "theme.json").read_text())

    def tearDown(self):
        self.temp.cleanup()

    def save(self):
        (self.root / "theme.json").write_text(json.dumps(self.manifest))

    def expect(self, fragment):
        self.save()
        findings = validator.validate(self.root)
        self.assertTrue(any(fragment in finding for finding in findings), findings)

    def test_example_is_valid(self):
        self.assertEqual(validator.validate(self.root), [])

    def test_required_manifest_field_is_enforced(self):
        del self.manifest["metadata"]["author"]
        self.expect("author")

    def test_created_at_format_is_enforced(self):
        self.manifest["metadata"]["created_at"] = "not-a-date"
        self.expect("date-time")

    def test_svg_cannot_be_declared_as_video(self):
        asset = self.manifest["assets"][0]
        asset["kind"] = "video"
        asset["technical"] = {
            "width_px": 320, "height_px": 180,
            "pixel_aspect_ratio": {"num": 1, "den": 1},
            "scan": "progressive", "frame_rate": {"num": 30, "den": 1},
            "duration_frames": 60, "audio_codec": "none",
        }
        self.manifest["sequences"][0]["items"][0]["duration"] = {"num": 2, "den": 1}
        self.expect("asset kind/media type mismatch")

    def test_oversize_payload_is_rejected_without_reading_it(self):
        with (self.root / "assets/station-mark.svg").open("r+b") as stream:
            stream.truncate(validator.MAX_FILE_BYTES + 1)
        self.expect("payload exceeds 256 MiB")

    def test_slide_sidecar_shape_is_enforced(self):
        image_path = self.root / "slides/card.png"
        image_path.parent.mkdir()
        image_path.write_bytes(b"\x89PNG\r\n\x1a\n")
        sidecar_path = self.root / "slides/card.json"
        sidecar_path.write_text(json.dumps({
            "schema_version": "1.0.0", "id": "card",
            "content_type": "ident_card", "image_asset_id": "card_image",
        }))
        for path, media in ((image_path, "image/png"), (sidecar_path, "application/json")):
            self.manifest["files"].append({
                "path": path.relative_to(self.root).as_posix(),
                "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                "media_type": media,
            })
        self.manifest["assets"].append({
            "id": "card_image", "path": "slides/card.png", "kind": "raster",
            "role_tags": ["station_id"], "source": "self-authored test",
            "license": "CC0-1.0", "technical": {
                "width_px": 1, "height_px": 1,
                "pixel_aspect_ratio": {"num": 1, "den": 1},
                "scan": "progressive", "alpha": False,
            },
        })
        self.manifest["slides"].append({
            "id": "card", "image_asset_id": "card_image", "sidecar_path": "slides/card.json",
        })
        self.expect("duration")


if __name__ == "__main__":
    unittest.main()
