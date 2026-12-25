# Changelog

Version = tag; both crates carry the same version.

## 0.3.0

Working version, only lightly tested, may change.

- (written with AI help, Claude Sonnet 5.5) Replace by id against an expected revision (`StorageProvider::replace` of fs-kernel-storage 0.9.1): the revision of a file (`Entry::etag`) is the sha256 of its bytes as hex (a file over the checksum limit has none and cannot be replaced), a stale `expect` answers `RevisionConflict { current }`, the new bytes are staged and renamed over, never through a link; moved from fs-lib-storage-local@935f02c9 (head of the retired repo), cut again here.
- (written with AI help, Claude Sonnet 5.5; security class) `replace` copies ONLY the permission bits 0o777 of the old file onto the new one (never setuid, setgid or sticky: a rename over the file does not clear them as a write does) and refuses a file that belongs to another user than the process (Unix; `Forbidden`, capability `storage.replace.foreign-owner`). Rows: modes 4755, 2755, sticky, plain 640; the foreign-owner row runs as root only.
- (written with AI help, Claude Sonnet 5.5) Rename, names only: the folded crates `fs-lib-storage-local` and `fs-lib-storage-blobs` are `fs-module-files-storage-local` and `fs-module-files-storage-blobs` (folders, package names, library names, use paths, lock); no code line changed. No other repo depends on either name.
- (written with AI help, Claude Sonnet 5.5) The seam F5b, ONE blob store: the crate `fs-lib-storage-blobs` (moved from fs-lib-storage-local@0c4c0e11bdb86926239a324deceda52522a3de91, `crates/fs-lib-storage-blobs`, content-addressed, one owner per root, an owner file that refuses another person) is the store behind `store_blob`, `stat_by_ref` and `open_by_ref`; the local folder only delegates (`LocalFolder::with_blobs`). The service opens the store in `blobs/` of its data folder (never in the shown folder); a store of another person or a disk that refuses it stops the start. Changed from the moved code: the API only (storage 0.9.1: `StorageCaps::none().with_range(true)`), and ONE added check: a reference whose `iri` is not `urn:sha256:<its hash>` is `NotFound` (the row of the first local implementation, now in `Digest::from_ref`). `publish = false`. `semver.yml` no longer gates `fs-files-service`.
- (written with AI help, Claude Sonnet 5.5) The move onto the 0.17 family (conversion only, no new command): fs-rpc 0.17.0, fs-kernel-interfaces and -module 0.9.0, fs-kernel-storage 0.9.1, fs-kernel-way 0.15.1, fs-kernel-service-shell 0.16.0, fs-kernel-types 0.2.6 (the name `fs-types` is `fs-kernel-types`). The caller comes from `fs-kernel-way`; the way from `edge_way()`; the data folder is a `PrivateDataDir` (created if missing and made private at the start, nothing is written into it; NEW start refusal, a tightening: a link, a folder of another owner or an ancestor that others can change stops the start); the catalog is read with `ModuleCatalog::parse` and is the typed shape (`catalog_version` 1.0.0, the help text of a command is a key of the words, the eight help texts moved word for word into `texts/en.mf2` and `texts/de.mf2`); the owner client of the module person comes from the service shell (no `fs-person-service` dependency). In the folded crate: the capabilities are built with `StorageCaps::none()` and the `with_*` builders (same flags), the etag is a `Revision` (same text). Contract version stays 0.0.2.
- (written with AI help, Claude Sonnet 5.5) Fold, a pure move (moved from fs-lib-storage-local@b6f7ef66c88c1d9faebf950a36b0ba170e648c43): the crate `fs-lib-storage-local` is now a crate of this workspace (`crates/fs-lib-storage-local`), files taken byte for byte from commit b6f7ef66c88c1d9faebf950a36b0ba170e648c43 of the repo `fs-lib-storage-local` (the source of its release 0.2.0, which was never tagged). Changed only: the manifest says `publish = false` (the crate is not released again), the service depends on it by path, `rust-version` comes from this workspace (1.95, was 1.89), the lock. No code change; no behaviour change. `fs-lib-storage-blobs` of the old repo follows in the by-ref head; the open cards of the old repo moved into CHECKLIST.md.

## 0.2.0

Working version, only lightly tested, may change.

- (written with AI help, Claude Sonnet 5.5, builder) Changed (behaviour): `files.list` without the argument `folder` lists the folder that is the record of the call (for a caller that sends a row that way; the released window does not yet, so folders still cannot be opened there); before, it listed the root. Without both it lists the root as before; with `trash` the record is not read.
- A file (or anything that is no folder) where a folder is wanted is refused with its own word `files-not-a-folder` and a sentence (en, de), in `files.list` and likewise for the target of a new folder or a move; before, the word was `rejected`.
- A living folder row offers `files.list` (in `may`, and in the actions of the form `rows`), so a window may send it; a file row does not. The contract version is 0.0.2. The released window still cannot open a folder: it needs a starter and a frontend that send it.
- The release caller is pinned to the tooling that signs packages with a purpose.

## 0.1.0

Working version, only lightly tested, may change.

- First release (written with AI help, Claude Sonnet 5.5, builder): RPM `fs-module-files` and a Windows MSI. The service and its eight `files.*` commands as described under 0.0.1.
- All contracts, `fs-lib-storage-local` 0.2.0 and the module person (0.7.2) come from the registry; the dev patch is gone. `fs-rpc` stays at 0.7.x because the person service 0.7.2 is built on it.
- The package carries the packed words (en, de) below `catalog/texts/`, made from `texts/` by the packaging step.
- Needs the module person 0.6.3 or newer.
- With a damaged or unreadable id index of the files folder the service does not start and says so (en, de): the file, that nothing was changed, and the way out (move the file aside; what is in the trash is taken in again at the next start). The text is on the standard error of the service; the window of fs-starter 0.9.0 only says that the module is not reachable. Answers over the door carry no path.
- Tried once, by hand-driven input, in a container with its own home (the packaged RPM, built locally, fs-starter 0.9.0, module person 0.7.2, the frontend of fs-files): list, new folder, move to the trash, restore, and the start with a damaged index. Not tried: rename, move, delete for good, entering a folder, Windows by hand. Seen there: the frontend cannot draw its breadcrumb yet, and the head of the name column reads "Person".

## 0.0.1

- Pin only (written with AI help, Claude Sonnet 5.5): fs-rpc, fs-kernel-rights, fs-kernel-service-kit and fs-kernel-service-shell are taken from the registry at 0.7.0 (fs-kernel-interfaces 0.7.0 already was); the git-rev dev patch of the contracts is gone; MSRV 1.95. The module person comes from the registry at 0.7.0 too; only fs-kernel-storage (publish = false, git rev of the fs-kernel-interfaces tag v0.7.0) and fs-lib-storage-local stay dev patches. No change of behaviour.
- 0.7.0 heads (R-2 names, written with AI help, Claude Sonnet 5.5, builder): the dependencies are `fs-kernel-storage`, `fs-kernel-interfaces`, `fs-kernel-module` (0.7.0); `Refusal` is built by `Refusal::from_wire`; `FilesRules` is a `Decide<Ask>` (typed `Allowed` / `Denied`), and its reasons are `Denied` constants. Fail closed: `FilesRules::new` no longer panics on an unreadable embedded `commands.json`; the rules then know no command, deny every ask (`no-rule`) and hide every field (`FilesRules::over` takes the text, test `rules_closed`).

- First slice (written with AI help, Claude Sonnet 5.5, builder). The form `rows@1.0.0` over the entries of a folder, the root or the trash, and the commands `files.list`, `files.get`, `files.folder.create`, `files.rename`, `files.move`, `files.trash`, `files.restore`, `files.delete`, over the storage contract and the local-folder provider. Not released: it builds against unreleased neighbours (see README). Working version, only lightly tested, may change.
