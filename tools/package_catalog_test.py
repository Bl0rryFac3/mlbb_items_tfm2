"""Package the catalog-only DLL and compatible assets for the 0.8.0 playtest."""
import argparse
import json
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("dll", type=Path, help="DLL built with --features catalog-test-080")
parser.add_argument("output", type=Path)
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
manifest = json.loads((root / "mod.mod_info").read_text())
manifest.update(name="MLBB Items (catalog test)", description="0.8.0 catalog test. Four-slot builds. Use a separate test save.")
manifest["dependencies"] = [{"mod_id": "base", "version": "=0.8.0"}]
overrides = json.loads((root / "mod.override_info").read_text())
overrides = {key: value for key, value in overrides.items() if "/ui/layout/" not in key}
with ZipFile(args.output, "w", ZIP_DEFLATED) as archive:
    for name in ["aseprite_resources", "effects", "setting", "text", "ui/banpick"]:
        for path in sorted((root / name).rglob("*")):
            if path.is_file():
                archive.write(path, "mlbb_items/" + path.relative_to(root).as_posix())
    for path in [*sorted(root.glob("*default.json")), root / "item-templates.json", root / "LICENSE", root / "thumbnail.png", root / "preview.png"]:
        archive.write(path, "mlbb_items/" + path.name)
    archive.writestr("mlbb_items/mod.mod_info", json.dumps(manifest, indent=2))
    archive.writestr("mlbb_items/mod.override_info", json.dumps(overrides, indent=2))
    archive.write(args.dll, "mlbb_items/mlbb_items.dll")
