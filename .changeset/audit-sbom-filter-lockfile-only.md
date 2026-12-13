---
"pnpm": minor
---

`pnpm audit` and `pnpm sbom` now resolve `--filter` and `--filter-prod` path and graph selectors directly from `pnpm-lock.yaml` when project `package.json` manifests are absent from disk.
