# Joint theme and asset pack v1

The [contract note](../../../docs/architecture/theme-asset-contract.md) states the authority, versioning, validation, and handoff rules. `theme.schema.json`, `slide.schema.json`, and `aesthetic.schema.json` are the Draft 2020-12 JSON Schemas. Consumers must also check the cross-file rules documented there.

Check the self-authored example's package invariants:

```sh
python3 contracts/theme-pack/v1/validate.py contracts/theme-pack/v1/examples/minimal
```

Run JSON Schema validation with a Draft 2020-12 validator in each consuming implementation. The standard-library script does not replace schema validation or a renderer's media decode checks.
