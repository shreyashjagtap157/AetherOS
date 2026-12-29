#!/usr/bin/env python3
"""Generate a deterministic CycloneDX-compatible JSON SBOM for AetherOS."""

import hashlib
import json
import pathlib
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[2]
REF = ROOT / "reference"
OUT = ROOT / "docs" / "generated" / "sbom.cdx.json"


def main() -> None:
    ws = tomllib.loads((REF / "Cargo.toml").read_text(encoding="utf-8"))
    members = ws.get("workspace", {}).get("members", [])
    components = []
    for m in sorted(members):
        manifest = REF / m / "Cargo.toml"
        if not manifest.exists():
            continue
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        pkg = data.get("package", {})
        lib_rs = REF / m / "src" / "lib.rs"
        main_rs = REF / m / "src" / "main.rs"
        src = lib_rs if lib_rs.exists() else main_rs
        sha = (
            hashlib.sha256(src.read_bytes()).hexdigest()
            if src.exists()
            else ""
        )
        components.append(
            {
                "type": "library",
                "name": pkg.get("name", m),
                "version": pkg.get("version", "0.1.0"),
                "hashes": [{"alg": "SHA-256", "content": sha}] if sha else [],
            }
        )

    sbom = {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {"component": {"type": "operating-system", "name": "AetherOS"}},
        "components": components,
    }
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(sbom, indent=2) + "\n", encoding="utf-8")
    print(f"Generated SBOM with {len(components)} components at {OUT}")


if __name__ == "__main__":
    main()
