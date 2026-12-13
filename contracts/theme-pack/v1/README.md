# Joint theme and asset pack v1

The [contract note](../../../docs/architecture/theme-asset-contract.md) states the authority, versioning, validation, and handoff rules. `theme.schema.json`, `slide.schema.json`, and `aesthetic.schema.json` are the Draft 2020-12 JSON Schemas. The checker validates all three schemas and the cross-file rules. Install the pinned validator first:

```sh
python3 -m pip install -r contracts/theme-pack/v1/requirements.txt
```

Check the self-authored example's package invariants:

```sh
python3 contracts/theme-pack/v1/validate.py contracts/theme-pack/v1/examples/minimal
```

The script enforces a 1 MiB manifest, 1 MiB JSON sidecars, 8 MiB SVGs, 256 MiB per payload, 1 GiB per pack, and 1024 files. It streams SHA-256 checks. Consumers still need their own media decoder and renderer safety checks.
