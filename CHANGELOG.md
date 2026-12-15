# Changelog

Version = tag; both crates carry the same version.

## 0.0.1

- Pin only (written with AI help, Claude Sonnet 5.5): fs-rpc, fs-kernel-rights, fs-kernel-service-kit and fs-kernel-service-shell are taken from the registry at 0.7.0 (fs-kernel-interfaces 0.7.0 already was); the git-rev dev patch of the contracts is gone; MSRV 1.95. Only the module person (rev 48b3f64e, replace by the served person tag, remove before tag), fs-kernel-storage (publish = false, git rev of the fs-kernel-interfaces tag v0.7.0) and fs-lib-storage-local stays a dev patch. No change of behaviour.
- 0.7.0 heads (R-2 names, written with AI help, Claude Sonnet 5.5, builder): the dependencies are `fs-kernel-storage`, `fs-kernel-interfaces`, `fs-kernel-module` (0.7.0); `Refusal` is built by `Refusal::from_wire`; `FilesRules` is a `Decide<Ask>` (typed `Allowed` / `Denied`), and its reasons are `Denied` constants. Fail closed: `FilesRules::new` no longer panics on an unreadable embedded `commands.json`; the rules then know no command, deny every ask (`no-rule`) and hide every field (`FilesRules::over` takes the text, test `rules_closed`).

- First slice (written with AI help, Claude Sonnet 5.5, builder). The form `rows@1.0.0` over the entries of a folder, the root or the trash, and the commands `files.list`, `files.get`, `files.folder.create`, `files.rename`, `files.move`, `files.trash`, `files.restore`, `files.delete`, over the storage contract and the local-folder provider. Not released: it builds against unreleased neighbours (see README). Working version, only lightly tested, may change.
