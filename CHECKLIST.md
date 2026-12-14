# Checklist: fs-module-files

What is left to complete THIS repo (English; public).

## Blocks a green CI and a release

- [ ] `fs-storage` is `publish = false` (branch `next/0.7.0` of fs-kernel-interfaces): release it, then drop the `[patch.freesynergy]` line and use the registry version.
- [ ] `fs-lib-storage-local` is not released (branch `unreviewed/first-slice`): release it, then drop the second `[patch.freesynergy]` line.
- [ ] The capability keys `files.*` are on the branch `unreviewed/capabilities-files-keys` of fs-kernel-interfaces: wait for the release that carries them (the starter drops a command with an unknown key), then raise `fs-interfaces`.
- [ ] Entry of the repo in the release tooling (the preapproved list, the module and repo rows of the blueprint catalog); a step of the owner of fs-tool-release.

## Slice 1 gaps

- [ ] Sorting by type: the storage contract has no such order (an order must run over pages); a card for the contract.
- [ ] Settings: `catalog/settings.toml` declares none; the root folder is the option `--root` and the default of the provider. Make the root and the trash name settings once the settings module takes them.
- [ ] `files.delete` finds the entry in the trash by walking its pages (O(trash)); ask the contract for "is this in the trash".
- [ ] Taking back of a change (the log), the change feed, `expect` (compare-and-set): not in this slice.
- [ ] Rights beyond the owner (groups, several persons): the local folder serves one person.
- [ ] Search (`files.search`), then join the kind `entry` to the set `records.read` and name it by `name` (the kit row `names-not-readable` wants get, list and search).
- [ ] Upload, search, S3, sharing, previews, versions; sensitive files.
- [ ] Windows: build and smoke test run in CI only; not tried by hand.
