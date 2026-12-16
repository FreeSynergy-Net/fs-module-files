# Checklist: fs-module-files

What is left to complete THIS repo (English; public).

## Blocks a green CI and a release

- [x] `fs-kernel-storage` is `publish = false` (branch `next/0.7.0` of fs-kernel-interfaces): release it, then drop the dev `[patch.freesynergy]` block (git rev) and use the registry versions. (done 16.12.2026)
- [x] `fs-lib-storage-local` is not released (branch `unreviewed/first-slice-070`): release it, then drop its entry in the dev patch block. (done 16.12.2026)
- [x] The capability keys `files.*` are in `capabilities.txt` of fs-kernel-interfaces `next/0.7.0`: wait for the 0.7.0 release, then the dependencies need no patch. (done 16.12.2026)
- [x] Entry of the repo in the release tooling (the preapproved list, the module and repo rows of the blueprint catalog); a step of the owner of fs-tool-release. (done 16.12.2026: the preapproved list meant here is `.fs/preapproved.toml` of fs-tool-release; it is not the allow list of the registry, see the next line)
- [ ] The registry `fs-crates` has no line for this repo in `allowed-sources.txt`: needed only if the crates `fs-files` and `fs-files-service` are to be served (the RPM and MSI do not need it).

## Slice 1 gaps

- [ ] The start refusal for a damaged index reaches only the standard error of the service; the window says "module not reachable". The host needs a way to show the reason.
- [ ] The storage library gives that refusal as a text with a code in front (`storage.index-unreadable:`), which `open_problem` takes apart; ask for a typed reason with the file.
- [ ] Sorting by type: the storage contract has no such order (an order must run over pages); a card for the contract.
- [ ] Settings: `catalog/settings.toml` declares none; the root folder is the option `--root` and the default of the provider. Make the root and the trash name settings once the settings module takes them.
- [ ] `files.delete` finds the entry in the trash by walking its pages (O(trash)); ask the contract for "is this in the trash".
- [ ] Taking back of a change (the log), the change feed, `expect` (compare-and-set): not in this slice.
- [ ] Rights beyond the owner (groups, several persons): the local folder serves one person.
- [ ] Search (`files.search`), then join the kind `entry` to the set `records.read` and name it by `name` (the kit row `names-not-readable` wants get, list and search).
- [ ] Upload, search, S3, sharing, previews, versions; sensitive files.
- [ ] Windows: build and smoke test run in CI only; not tried by hand.
- [ ] 15.12. After the common connection base (cooperation-platforms plan, revision 9): a platform as a storage PLACE: a new storage provider kind per platform that can store (Telegram saved messages/channel, Matrix media, mail attachments); `files` shows it like any other place, marked "robust, not secret"; its own small package with its own row, after the mail and Matrix kinds
- [ ] 15.12. The picture, sound and capture modules need two commands of this module (module lacks command): a way to store bytes and get back a `FileRef`, and a way to read the FACTS of a stored file (media type, size, and for an image width and height) under the caller's rights; a foreign or missing file answers NotFound alike. Until then the picture module asks a port with a fake.
- [ ] 15.12. Hash: `FileRef` of the object model names SHA-256, this module hashes with blake3: settle which one is the identity of a file (one answer, in the contract) before the media modules attach files.
