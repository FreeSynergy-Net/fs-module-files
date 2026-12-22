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
- [ ] 21.12. Crates missing from the allowed-sources list in the crate registry · Not needed for the packages; needed before publishing
- [ ] 21.12. Damaged index refusal drops the reason, service shows a generic failure · Must name the file, say nothing was changed, and give the way out; the message is a text object; must close before the 0.1.0 tag
- [ ] 21.12. File replace with expected revision (compare-and-swap), offered by the local-folder and git kinds · Needed for writing a file back safely; the files module never replaces silently today
- [ ] 21.12. Files module hashes with the wrong algorithm · the module hashes with blake3 while the reference type names SHA-256; open card since 15.12
- [ ] 21.12. Files module names dropped and sorting by type refused · The files module drops names and refuses sorting by type; these are kept
- [ ] 21.12. Files module texts and person 0.6.3 · Files module packs its texts and needs person 0.6.3 or later; raw keys appear in the heads
- [ ] 21.12. Full review of the files module and storage library, gate row 654, never closed · Rights and path access review; must close before the 0.1.0 tag
- [ ] 21.12. Implement stat-by-reference and open-by-reference in the files module, with per-file SHA-256
- [ ] 21.12. Import of pictures from outside the device · bringing a file in from outside is a later card at the files module
- [ ] 21.12. iOS file access only through the system picker and remembered bookmarks · an iOS object to pick and remember foreign places; no free paths
- [ ] 21.12. Missing commands for facts by reference and a way in for bytes · two commands are missing, with their own card from 15.12
- [ ] 21.12. Module files: grid face · Not in slice 1.
- [ ] 21.12. Module files: previews · Not in slice 1.
- [ ] 21.12. Module files: rescan as a command · Not in slice 1.
- [ ] 21.12. Module files: S3 storage · Not in slice 1.
- [ ] 21.12. Module files: search · Not in slice 1.
- [ ] 21.12. Module files: sensitive-file marks · Not in slice 1.
- [ ] 21.12. Module files: sharing · Not in slice 1.
- [ ] 21.12. Module files: sidebar of pinned folders · Not in slice 1.
- [ ] 21.12. Module files: sorting by type · Not in slice 1.
- [ ] 21.12. Module files: upload and resumable uploads · Not in slice 1; to be built in the module and lib first.
- [ ] 21.12. Release 0.0.1 · Version 0.0.1 is working but not released
- [ ] 21.12. Run the packaged service once with the starter in its own home (list, new folder, trash, restore), or say in the changelog it was not tried
- [ ] 21.12. SECURITY Permit profile for read-only seats · Read-only seats need a permit profile in the files module
- [ ] 21.12. Sharing, previews and versions for files · Not in the first slice
- [ ] 21.12. Thumbnails, editing, EXIF removal and sharing of pictures · later cards: thumbnails as a derived cache owned by the files module, paint editing as the second step, metadata removal as a module card
- [ ] 21.12. Trashed folder can be listed by id and offers rename, move and trash that the provider then refuses · Offer nothing there
- [ ] 21.12. Upload and search for the files module · Not in the first slice
- [ ] 22.12. Publication (CUT-publication.md, joint; starts after facets F1-F3): record kind `Publication` in this module (base revision + digest per file; slice 1 DONE locally 23.12. as DATA: a `kinds` entry in catalog/commands.json (extends Object, 7 fields, state/source/target read-only, sets empty until the host serves the kind); open: join `records` + `records.trash` when the host serves it, a plain `commands.toml` source (fs-blueprint) instead of the hand-edited json, how the workflow creates read-only fields (host create path), `names`, state objects, owned parts for several files (ask C5/C10 whether M9 is in host 0.3), kit rows, typed values for format/revision/baseDigest; draft ideas/DRAFT-publication-sheet.md); export workflow with mode plain|tracked and the choice objects overwrite/rename/merge/cancel over form.ask (P1, P2)
- [ ] 22.12. Tracked mode: nobody else writes the target; a foreign change is overwritten again with a log line, the foreign content kept as an untrusted blob with a size cap as data; workflows `publication.rewrite`, `publication.check`, `publication.stop`; atomic write, caps, audience (P3, M1/M4/M5; both advisors)
- [ ] 22.12. Secret fields are emptied in the host export path, kit row: no secret field reaches a format (P4; security, both advisors, before any format package exports a kind with secret fields)
- [ ] 22.12. Forget path: tracked files and kept blobs deleted, id-only tombstone; read rule on Publication (P5, M2/M3)
- [ ] 22.12. Cards K1-K3: plain merge uses a TRANSIENT foreign record (only if the format can read the kind); re-check the digest right before the rename; the log never invents an actor ("unknown") and escapes its fields
- [ ] 23.12. Files seam words (NOTE-files-module-plan step 4): `files.store` (stream in, `FileRef` out, SHA-256, same answer whether the bytes existed), `files.stat` and `files.open` by `FileRef`; answer only if the caller sees a record that points at that content (a hash is never a right); stored type = measured; size limit as data with a floor; no bytes in arguments; closes the cards "wrong algorithm", "stat/open by reference" and "two commands missing"; needs interfaces 0.7.19 and F5b (C7); rows both advisors
- [ ] 23.12. Content (steps 5-6): the base kinds `MediaObject`/`ImageObject`/`AudioObject`/`VideoObject` are ALREADY released in fs-types 0.2.1 (fields `content`, `encoding_format`, `content_size`, `upload_date`), so no own sheet is needed; open here: serve them (files words write the `content` reference through the seam) and `Folder` as a `Collection` with items by reference (no `FileEntry` kind), which waits for the `Collection` base kind (not published yet; object-layer section 2); `content()` on the host is C5's side
- [ ] 23.12. Refcount delete (K3) before clone is offered: purge of one record keeps bytes still referenced; Forget erases the bytes even when shared; decide what the other holder's record shows ("content forgotten") before P5
- [ ] 23.12. Publication place is a typed value `{folder: Reference, name: FileName}`; `FileName` checks inside (no separator, no `..`, no control chars, no Windows reserved names, no trailing dot or space), resolved at write time with no-follow
- [ ] 23.12. Platforms (CLAUDE.md section 4): file-system calls (no-follow open, atomic rename, sync) stay behind the storage port with a Unix, a Windows and a no-fs (browser, WASI) implementation; the module core adds no OS call; check wasm32-unknown-unknown and wasm32-wasip2 for `fs-files` (logic crate) and note the result here
- [ ] 23.12. Browser / no-fs side of the storage port (WASM): the port must offer what a wasm build can serve without an OS file system: an in-memory implementation (tests, WASI without preopens) and an origin-private store implementation (browser, OPFS) behind the same trait; operations the port names are small and async-neutral: stage + atomic publish (an OPFS swap or an in-memory map swap), open by reference with range reads, stat, sync (no-op where the platform has none), no symlink concept (the no-follow rule is a no-op there, stated in the port's docs); hashing (SHA-256) and streaming stay in the port's shared code, not per platform; kit rows run against all implementations
- [ ] 23.12. Folder sheet (draft ideas/DRAFT-folder-sheet.md): kind `Folder` extends `Collection`, items by reference (`items@1`), name as `FileName`, roots as folders with a read-only `root` marker, no disk path in a record; Rust once `Collection` is published (C1) and `items@1` is a row (C6, F1); 6 kit rows in the draft
