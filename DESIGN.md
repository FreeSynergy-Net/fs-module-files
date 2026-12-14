# Design

Pattern: Adapter. The module binds the form source (`page`, `invoke`) to the trait `StorageProvider` of the storage contract.

- Two crates. `fs-files` holds the logic and no door: `Scope` (value object: root, one folder by entry id, trash, and an order),
  `entry_row` (projection), `Offer` (what a page and a row offer, from data tables and the capabilities of the provider), `Files`
  (the one object commands and pages talk to; it tells the provider what is wanted), and one command object per key in a registry.
  `fs-files-service` holds the door: `FilesCore` (`ModuleRead`, `ModuleCore`), `FilesRules`, the options, the maker and the binary.
- The asker is the person of the request; the provider is asked as that person (`asking`). The rules refuse every actor that is
  not the owner in person; what else a call needs is the provider's answer, asked once.
- Roots are found by their kind (`RootKind`), never by id or name; trash and "My files" names stay the provider's data.
- Delete for good takes only what stands on the top level of the trash (checked by walking the trash pages), so a living entry is
  never purged by this command.
- The folder is data (`FilesRoot`: the default of the provider, or `--root DIR`). The module keeps no store of its own; the index
  of ids and the trash live in the hidden folder of the shown folder (the provider's business).
- Texts and labels are words in `texts/` (en, de), packed by the packer of fs-tool-release; icons are not in this repo.
- Not copied from the module group: no store (`objects.db`), no names of people, no sample data, no nesting or invitations.
