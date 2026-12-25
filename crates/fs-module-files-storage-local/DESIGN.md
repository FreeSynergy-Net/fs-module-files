# Design

Pattern: Adapter. One type, `LocalFolder`, implements `StorageProvider`; each trait method hands over to one operation
file (`read`, `write`, `mutate`, `trash`); disk access is only in `disk.rs` (cap-std).

- Real names: the entry name is the file name on disk. The reserved hidden folder (`.fs-files`, a field of the config)
  is never listed.
- Ids: the contract wants ids that survive rename and move, so the id cannot be the path. A small TOML index in the
  hidden folder maps id to the real path; ids are made the first time a file is seen (so files put in from outside get
  one at the next list). A rename or move through this provider rewrites the index (also below a folder) and, if the
  index cannot be saved, undoes the disk move. A rename done outside gives the file a new id.
- Trash: a trashed tree is moved whole into `<hidden>/trash/<id>` and keeps its id; the record keeps the old name and
  place, restore is one rename back (or to the given folder; to "My files" when the old folder is gone). No copy.
- Staging: a write streams into `<hidden>/stage`, hashes while it writes, then renames into place; a failed or
  cancelled write leaves nothing.
- Confinement: `cap-std` refuses `..`, absolute paths and symlinks leaving the root; ids are never paths, and `EntryName`
  is checked before any call. Symlinks are listed as `Link` and never followed.
- Checksum: `file_ref` (sha256) for files up to `checksum_limit`, cached by size and time; larger files answer `None`.
- Change log: in memory, tokens carry the start time, so an old token answers `Changed`.
