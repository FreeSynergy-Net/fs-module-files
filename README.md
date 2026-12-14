# fs-module-files

The service of FreeSynergy Files: it serves the folders and files of a real local folder to the forms host as the form `rows`,
and takes the commands to list, look up, make a folder, rename, move, trash, restore and delete for good.

Status: working version, only lightly tested, may change. Version 0.0.1, first slice, not released.

## What works

- Form `rows@1.0.0` over the entries of a folder, the root or the trash, with the fields `name`, `kind`, `size`, `modified`,
  `type` (media type), `id` and `state` (`trash`). Every row says what it offers (`may`): rename, move and trash on a living
  row, restore and delete on a row in the trash; a page offers a new folder on the root and on a folder, never in the trash.
  What the storage cannot do is not offered.
- Commands (capability keys): `files.list`, `files.get`, `files.folder.create`, `files.rename`, `files.move`, `files.trash`,
  `files.restore`, `files.delete` (for good, and only for what is in the trash). Writes are for people only (`human_only`).
- Sorting by name, date or size, paged. Names are checked once (no `..`, no separator, no control character); an id is never a
  path; the provider confines every access to the folder.
- The folder is `~/FreeSynergy/Files` by default; `--root DIR` names another one. Nothing is started against it by the tests
  (they use temporary folders).

## What it is not (slice 1)

No upload, no search, no S3, no sharing, no previews, no versions, no sorting by type, no taking back of a change, no change
feed, no sensitive-file handling. One person, one folder: the rights are the folder's owner (the module person "me") and the OS.
It needs the module `person` for the owner and does not start without it. See `CHECKLIST.md` and `DESIGN.md`.

## Layout

- `crates/fs-files`: the logic over the trait `StorageProvider` of `fs-storage`: scope, rows, offers, command objects. No door.
- `crates/fs-files-service`: the door: `FilesCore` (a `ModuleCore` for `fs_rpc::Guarded`), the rules, serve, maker, the binary
  `fs-files-service`, and the embedded copy of the catalog.
- `catalog/`: `commands.json`, `forms.json`, `types.bin`, `settings.toml`; `texts/`: the words (en, de).

## Building

The storage contract `fs-storage` (branch `next/0.7.0` of fs-kernel-interfaces) and the provider `fs-lib-storage-local` are not
released: the workspace patches them to local checkouts next to this one (`../ki-next`, `../fs-lib-storage-local`). A CI-green
build waits for their release (see `CHECKLIST.md`). The capability keys `files.*` wait for the release of the branch
`unreviewed/capabilities-files-keys` of fs-kernel-interfaces: the starter drops a command whose key it does not know.

Licence: MIT OR Apache-2.0.
