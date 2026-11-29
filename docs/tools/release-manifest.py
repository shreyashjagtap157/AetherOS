#!/usr/bin/env python3
"""Generate a deterministic release provenance manifest for AetherOS."""

import hashlib
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
SBOM = ROOT / "docs" / "generated" / "sbom.cdx.json"
OUT = ROOT / "docs" / "generated" / "release-manifest.json"


def sha256_file(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    artifacts = []
    if SBOM.exists():
        artifacts.append(
            {
                "name": "sbom.cdx.json",
                "path": "docs/generated/sbom.cdx.json",
                "sha256": sha256_file(SBOM),
            }
        )
    manifest = {
        "schema": "aetheros-release-manifest/v1",
        "artifacts": artifacts,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print(f"Generated release manifest with {len(artifacts)} artifact(s) at {OUT}")


if __name__ == "__main__":
    main()
