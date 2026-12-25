# Checklist: fs-module-files

What is left to complete THIS repo (English; public).

## Blocks a green CI and a release

- [x] `fs-kernel-storage` is `publish = false` (branch `next/0.7.0` of fs-kernel-interfaces): release it, then drop the dev `[patch.freesynergy]` block (git rev) and use the registry versions. (done 16.12.2026)
- [x] `fs-lib-storage-local` is not released (branch `unreviewed/first-slice-070`): release it, then drop its entry in the dev patch block. (done 16.12.2026)
- [x] The capability keys `files.*` are in `capabilities.txt` of fs-kernel-interfaces `next/0.7.0`: wait for the 0.7.0 release, then the dependencies need no patch. (done 16.12.2026)
- [x] Entry of the repo in the release tooling (the preapproved list, the module and repo rows of the blueprint catalog); a step of the owner of fs-tool-release. (done 16.12.2026: the preapproved list meant here is `.fs/preapproved.toml` of fs-tool-release; it is not the allow list of the registry, see the next line)
- [ ] The registry `fs-crates` has no line for this repo in `allowed-sources.txt`: needed only if the crates `fs-files` and `fs-files-service` are to be served (the RPM and MSI do not need it).

## Slice 1 gaps

- [ ] The start refusal for a damaged index reaches only the standard error of the service; the window says "module not reachable". The host needs a way to show the reason. It must name the file, say nothing was changed and give the way out; the message is a text object; must close before the 0.1.0 tag.
- [ ] The storage library gives that refusal as a text with a code in front (`storage.index-unreadable:`), which `open_problem` takes apart; ask for a typed reason with the file.
- [ ] Sorting by type across pages: needs `Sort::Type` (and `#[non_exhaustive]` on `Sort`) in the next BREAKING interfaces release, providers order by it (Advisor1 told C6). Ordering belongs to the host's generic sort, not to this frozen core (Advisor4 23.12.): the rule moves there; the module does not order by type. The local code commit "sort by type for a one-page folder" stays local and unlanded (classified, CLAUDE.md 11).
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
- [ ] 21.12. File replace with expected revision (compare-and-swap), offered by the local-folder and git kinds · Needed for writing a file back safely; the files module never replaces silently today
- [ ] 21.12. Full review of the files module and storage library, gate row 654, never closed · Rights and path access review; must close before the 0.1.0 tag
- [ ] 21.12. Stat-by-reference and open-by-reference with per-file SHA-256: NOT in this module any more (decision: the HOST `content()` (C5) reads media records under `sees`; no files.store/stat/open over foreign references). Keep only the hash question (blake3 vs SHA-256, line above) here; delete this line when the host `content()` is released.
- [ ] 21.12. Import of pictures from outside the device · bringing a file in from outside is a later card at the files module
- [ ] 21.12. iOS file access only through the system picker and remembered bookmarks · an iOS object to pick and remember foreign places; no free paths
- [ ] 21.12. Module files: grid face · Not in slice 1.
- [ ] 21.12. Module files: previews · Not in slice 1.
- [ ] 21.12. Module files: rescan as a command · Not in slice 1.
- [ ] 21.12. Module files: S3 storage · Not in slice 1.
- [ ] 21.12. Module files: search · Not in slice 1.
- [ ] 21.12. Module files: sensitive-file marks · Not in slice 1.
- [ ] 21.12. Module files: sharing · Not in slice 1.
- [ ] 21.12. Module files: sidebar of pinned folders · Not in slice 1.
- [ ] 21.12. Module files: upload and resumable uploads · Not in slice 1; to be built in the module and lib first.
- [ ] 21.12. Run the packaged service once with the starter in its own home (list, new folder, trash, restore), or say in the changelog it was not tried
- [ ] 21.12. SECURITY Permit profile for read-only seats · Read-only seats need a permit profile in the files module
- [ ] 21.12. Sharing, previews and versions for files · Not in the first slice
- [ ] 21.12. Thumbnails, editing, EXIF removal and sharing of pictures · later cards: thumbnails as a derived cache owned by the files module, paint editing as the second step, metadata removal as a module card
- [ ] 21.12. Trashed folder can be listed by id and offers rename, move and trash that the provider then refuses · Offer nothing there
- [ ] 21.12. Upload and search for the files module · Not in the first slice
- [ ] 22.12. Publication (CUT-publication.md, joint; starts after facets F1-F3): record kind `Publication` in this module (base revision + digest per file; slice 1 DONE locally 23.12. as DATA: a `kinds` entry in catalog/commands.json (extends Object, 7 fields, state/source/target read-only, sets empty until the host serves the kind); open: join `records` + `records.trash` when the host serves it, a plain `commands.toml` source (fs-blueprint) instead of the hand-edited json, a NATIVE start word `publication.start` sets the read-only facts, run by the export workflow (door: person or person-initiated run, sees on the source, M5 audience confirm; never a generic host create); `format` read-only when the sets join; a commands.toml source for both json copies, `names`, state objects, owned parts for several files (host 0.3 has only `owned` reference fields whose records go with the parent, no read through the parent: a host card after 0.3.0, C5; slice 1 stays one file), kit rows, typed values for format/revision/baseDigest; draft ideas/DRAFT-publication-sheet.md); export workflow with mode plain|tracked and the choice objects overwrite/rename/merge/cancel over form.ask (P1, P2)
- [ ] 22.12. Tracked mode: nobody else writes the target; a foreign change is overwritten again with a log line, the foreign content kept as an untrusted blob with a size cap as data; workflows `publication.rewrite`, `publication.check`, `publication.stop`; atomic write, caps, audience (P3, M1/M4/M5; both advisors)
- [ ] 22.12. Secret fields are emptied in the host export path, kit row: no secret field reaches a format (P4; security, both advisors, before any format package exports a kind with secret fields)
- [ ] 22.12. Forget path: tracked files and kept blobs deleted, id-only tombstone; read rule on Publication (P5, M2/M3)
- [ ] 22.12. Cards K1-K3: plain merge uses a TRANSIENT foreign record (only if the format can read the kind); re-check the digest right before the rename; the log never invents an actor ("unknown") and escapes its fields
- [ ] 23.12. Seam use (corrected by Advisor1 23.12.): NO `files.store/stat/open` over foreign references (no module reads another module's record). The host's `content()` (C5, step 5) holds the provider, checks `sees` on its own media record and calls stat_by_ref / open_by_ref; bytes in by the host's create of a media record via invokeWithBlob (store_blob); bytes out by FormSource.blob(record, field). Mine here: words for this module's OWN kinds (Folder, Publication) and actions such as "upload into a folder" that create the media record through the host; both sides on ONE provider root (same store; K1 the host's provider is scoped to the host's OWN blob root from Places, so a crafted ref never opens the vault's sealed store or a foreign files root; K2 refcount and Forget-erase count references across BOTH doors, host sheet kinds and files' own kinds, so one door's purge never deletes bytes the other still shows); closes the cards "wrong algorithm" (one SHA-256 via the seam), "stat/open by reference" and "two commands missing" once the host side exists; rows both advisors (door)
- [ ] 23.12. Content (steps 5-6): the base kinds `MediaObject`/`ImageObject`/`AudioObject`/`VideoObject` are ALREADY released in fs-types 0.2.1 (fields `content`, `encoding_format`, `content_size`, `upload_date`), so no own sheet is needed; open here: serve them (files words write the `content` reference through the seam) and `Folder` as a `Collection` with items by reference (no `FileEntry` kind), which waits for the `Collection` base kind (not published yet; object-layer section 2); `content()` on the host is C5's side
- [ ] 23.12. Refcount delete (K3) before clone is offered: purge of one record keeps bytes still referenced; Forget erases the bytes even when shared; decide what the other holder's record shows ("content forgotten") before P5
- [ ] 23.12. Publication place is a typed value `{folder: Reference, name: FileName}`; `FileName` checks inside (no separator, no `..`, no control chars, no Windows reserved names, no trailing dot or space), resolved at write time with no-follow
- [ ] 23.12. Platforms (CLAUDE.md section 4): file-system calls (no-follow open, atomic rename, sync) stay behind the storage port with a Unix, a Windows and a no-fs (browser, WASI) implementation; the module core adds no OS call; check wasm32-unknown-unknown and wasm32-wasip2 for `fs-files` (logic crate) and note the result here
- [ ] 23.12. Browser / no-fs side of the storage port (WASM): the port must offer what a wasm build can serve without an OS file system: an in-memory implementation (tests, WASI without preopens) and an origin-private store implementation (browser, OPFS) behind the same trait; operations the port names are small and async-neutral: stage + atomic publish (an OPFS swap or an in-memory map swap), open by reference with range reads, stat, sync (no-op where the platform has none), no symlink concept (the no-follow rule is a no-op there, stated in the port's docs); hashing (SHA-256) and streaming stay in the port's shared code, not per platform; kit rows run against all implementations
- [ ] 23.12. Folder sheet (draft ideas/DRAFT-folder-sheet.md): kind `Folder` extends `Collection`, items by reference (`items@1`), name as `FileName`, roots as folders with a read-only `root` marker, no disk path in a record; export puts the exported file into a folder through THIS door under the caller's stamp (`item.add` on the Folder, write right checked here; the host never adds to a folder with its own rights, DESIGN-document-export-import 6.6); slice 1 is NOT landed (Advisor4 23.12.): the kind `folder` (extends Collection, fields `name`, read-only `root`) goes into `commands.toml` of the sheet and is generated at package time by the module data mode (fs-tool-release 420ac25d), never into committed catalog/commands.json or its byte copy in the service crate; a local code commit with the json copies stays local; open: join `items@1`/records words when the host serves it (needs `Collection` released, C1 head a941252b, and `items@1` as a row, C6 F1), `name` as `FileName`, the 6 kit rows of the draft
- [ ] 23.12. Files-door client for the forms host (Advisor1): fs-forms-run (fs-kernel-forms) needs a client of THIS door that gives a host port a `FileRange` for a `FileRef` the person picked (first user: C8 map tiles port P3, CUT-map-component-package.md); never a direct file open in the host; the picked reference is checked against a record the caller sees (the seam rule), the range is bounded; scheduling depends on the host `content()` (C5, same seam) and on the `FileRange` type of the contract

## Folded crate `crates/fs-lib-storage-local` (moved from the repo fs-lib-storage-local@b6f7ef66c88c1d9faebf950a36b0ba170e648c43, 25.12.2026; its design is `crates/fs-lib-storage-local/DESIGN.md`)

- [ ] `fs-lib-storage-blobs` (the content-addressed blob store, a second crate of the old repo at its main 0c4c0e11: one root = one owner, `<root>/blobs/<aa>/<sha256>`, 15 kit rows, media type and picture size sniffed from the bytes) follows in the by-ref head (head C), with its review cards: lifecycle (delete, refcount) rows and code; K3 `open()` wipes ALL of staging and kills a second process's running write (lock the root or wipe only old files); K5 Windows race of two writers; K6 the disk work is blocking inside async fns and a full hash runs at every open (verify lazily).
- [ ] N1 (A1): rename the folded crate to `fs-module-files-storage-local` in the first head after the unfreeze; K2 (A4): one rule for the crate names of folds (observance crates carry the family prefix), pair 1 rules it.
- [ ] N2 (A1): a start row with the real person 0.9.0 before the 0.3.0 TAG (the tests use made-up callers).
- [ ] K1 (A4): `metainfo.xml` lists 0.3.0 before the TAG (done in the head that carries this line); release metadata stays a TAG step.
- [x] The moved `crates/fs-lib-storage-local/Cargo.toml` named a working paper in a comment (closed 25.12.2026: the comment says the reason in words now).
- [ ] Run the conformance kit with a group root and several persons once the contract can model a single-person folder (today 197 of 211 rules are named skips).
- [ ] Do the disk work off the async executor (`spawn_blocking`) for big copies and hashes.
- [ ] The change log is kept in memory forever while the provider runs: persist it or give it a bound.
- [ ] Detect renames done outside the provider (id by file identity) so ids survive them; today remove + create gives a new id.
- [ ] Outside changes not seen yet: edited files (note `Updated`, deduped against own writes by size, mtime or hash) and children of an outside-deleted folder.
- [ ] The files module must start the outside-change watcher (`watch` with `notify` 8.2.2 exists in the crate).
- [ ] Media type by file content (`infer`) as a second guess after the extension; store the caller's `media_type` of a write.
- [ ] Copy a link as a link when the contract says how to name its target.
- [ ] `Delete::Purge` itself refuses an entry that is not in the trash, so check and delete are one step.
- [ ] Between the free-name check and the rename another program can create the target: use a no-replace rename where the system has one.
- [ ] `list` builds every entry before paging and reads files for their checksum under the lock, `roots` walks the whole tree: compute checksums on demand and the usage apart (a folder of photos stalls the service).
- [ ] Keep name and old place beside the trashed file (freedesktop `.trashinfo`), so a lost index costs no names.
- [ ] Windows CI job: the code uses no unix-only paths (only a symlink test is unix-only); the workspace caller `windows.yml` runs the crate's tests.
- [ ] Turso (not this crate; from the old list, kept until the database module's repo takes them): check the Turso progress every two to four weeks (Postgres interface, login and TLS, geo, file format); Turso 0.8.3 cannot re-key, so the forgetting run writes a new file with a new key and destroys the old one (prepare an upstream request).
