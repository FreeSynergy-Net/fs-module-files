//! The confined directory: every access to the disk goes through here.
//!
//! Pattern: Adapter (of `cap-std`) – nothing below can leave the root: `..`, absolute names and symlinks that point
//! out are refused by the library, not by our own string checks.

use crate::relpath::RelPath;
use cap_std::ambient_authority;
use cap_std::fs::{Dir, File, Metadata, OpenOptions};
use fs_kernel_storage::{Ctl, Kind, Usage};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::UNIX_EPOCH;

/// What the disk says about one path (the link itself, never its target).
#[derive(Clone, Copy, Debug)]
pub struct Meta {
    /// File, folder, link or something else.
    pub kind: Kind,
    /// Bytes of a file.
    pub len: u64,
    /// Last change in milliseconds since the epoch.
    pub modified_ms: Option<i64>,
}

impl Meta {
    fn of(m: &Metadata) -> Self {
        let t = m.file_type();
        let kind = if t.is_symlink() {
            Kind::Link
        } else if t.is_dir() {
            Kind::Folder
        } else if t.is_file() {
            Kind::File
        } else {
            Kind::Unknown
        };
        let modified_ms = m
            .modified()
            .ok()
            .and_then(|t| t.into_std().duration_since(UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_millis()).ok());
        Self {
            kind,
            len: m.len(),
            modified_ms,
        }
    }
}

/// The root folder, opened once.
#[derive(Debug)]
pub struct Disk {
    dir: Dir,
}

impl Disk {
    /// Open (and create when missing) the root.
    ///
    /// # Errors
    /// What the system says.
    pub fn open(root: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(root)?;
        Ok(Self {
            dir: Dir::open_ambient_dir(root, ambient_authority())?,
        })
    }

    /// The path itself, a link not followed.
    ///
    /// # Errors
    /// What the system says; `PermissionDenied` when the path would leave the root.
    pub fn meta(&self, p: &RelPath) -> io::Result<Meta> {
        self.dir.symlink_metadata(p.on_disk()).map(|m| Meta::of(&m))
    }

    /// Whether anything (a link too) is at `p`.
    #[must_use]
    pub fn exists(&self, p: &RelPath) -> bool {
        self.meta(p).is_ok()
    }

    /// The names below a folder, with their metadata.
    ///
    /// # Errors
    /// What the system says.
    pub fn children(&self, p: &RelPath) -> io::Result<Vec<(String, Meta)>> {
        let mut out = Vec::new();
        for e in self.dir.read_dir(p.on_disk())? {
            let e = e?;
            let Some(name) = e.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            out.push((name, Meta::of(&e.metadata()?)));
        }
        Ok(out)
    }

    /// Create a folder and its parents.
    ///
    /// # Errors
    /// What the system says.
    pub fn mkdir_all(&self, p: &RelPath) -> io::Result<()> {
        self.dir.create_dir_all(p.on_disk())
    }

    /// Rename or move inside the root.
    ///
    /// # Errors
    /// What the system says.
    pub fn rename(&self, from: &RelPath, to: &RelPath) -> io::Result<()> {
        self.dir.rename(from.on_disk(), &self.dir, to.on_disk())
    }

    /// Make a finished rename durable: sync the folder that holds `p` (the new bytes are synced before, the rename is not durable until its folder is).
    ///
    /// # Errors
    /// What the system says.
    pub fn sync_parent(&self, p: &RelPath) -> io::Result<()> {
        let parent = Path::new(p.on_disk())
            .parent()
            .filter(|d| !d.as_os_str().is_empty());
        self.dir
            .open(parent.unwrap_or_else(|| Path::new(".")))?
            .sync_all()
    }

    /// The number of hard links of the file `p` (1 for a file with no other name; always 1 where the system does not say).
    ///
    /// # Errors
    /// What the system says.
    #[cfg_attr(not(unix), allow(clippy::unused_self, clippy::unnecessary_wraps))] // the system says nothing there: always 1
    pub fn link_count(&self, p: &RelPath) -> io::Result<u64> {
        #[cfg(unix)]
        {
            use cap_std::fs::MetadataExt as _;
            Ok(self.dir.symlink_metadata(p.on_disk())?.nlink())
        }
        #[cfg(not(unix))]
        {
            let _ = p;
            Ok(1)
        }
    }

    /// Remove a file, a link or a whole folder.
    ///
    /// # Errors
    /// What the system says.
    pub fn remove_tree(&self, p: &RelPath) -> io::Result<()> {
        if self.meta(p)?.kind == Kind::Folder {
            self.dir.remove_dir_all(p.on_disk())
        } else {
            self.dir.remove_file(p.on_disk())
        }
    }

    /// Open a file for reading.
    ///
    /// # Errors
    /// What the system says.
    pub fn open_file(&self, p: &RelPath) -> io::Result<File> {
        self.dir.open(p.on_disk())
    }

    /// Open (and create when missing) the lock file `p` and hold an exclusive advisory lock on it until the returned file is dropped. The lock
    /// serializes the processes that use this provider on one root; a program that edits a file without it is not stopped by it.
    ///
    /// # Errors
    /// What the system says.
    pub fn lock_exclusive(&self, p: &RelPath) -> io::Result<std::fs::File> {
        let file = self
            .dir
            .open_with(p.on_disk(), OpenOptions::new().write(true).create(true))?
            .into_std();
        file.lock()?;
        Ok(file)
    }

    /// Give the file `to` the permissions of the file `from` (an edited script keeps its executable bit).
    ///
    /// # Errors
    /// What the system says.
    pub fn copy_permissions(&self, from: &RelPath, to: &RelPath) -> io::Result<()> {
        let permissions = self.dir.metadata(from.on_disk())?.permissions();
        self.dir.set_permissions(to.on_disk(), permissions)
    }

    /// Create a new file (never over an existing one).
    ///
    /// # Errors
    /// What the system says.
    pub fn create_new(&self, p: &RelPath) -> io::Result<File> {
        self.dir
            .open_with(p.on_disk(), OpenOptions::new().write(true).create_new(true))
    }

    /// Read a small file whole.
    ///
    /// # Errors
    /// What the system says.
    pub fn read_small(&self, p: &RelPath) -> io::Result<String> {
        let mut text = String::new();
        self.open_file(p)?.read_to_string(&mut text)?;
        Ok(text)
    }

    /// Write a small file whole, through a staging name and a rename (a crash leaves the old file).
    ///
    /// # Errors
    /// What the system says.
    pub fn write_small(&self, p: &RelPath, text: &str) -> io::Result<()> {
        let stage = p.parent().join(&format!("{}.part", p.name()));
        // A stale stage of an earlier crash is replaced.
        let _ = self.dir.remove_file(stage.on_disk());
        let mut f = self.create_new(&stage)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        self.rename(&stage, p)
    }

    /// Copy a file or a whole folder (links inside a folder are skipped, never followed).
    ///
    /// # Errors
    /// What the system says; `Interrupted` when `ctl` was cancelled.
    pub fn copy_tree(&self, from: &RelPath, to: &RelPath, ctl: &Ctl) -> io::Result<()> {
        if ctl.is_cancelled() {
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        match self.meta(from)?.kind {
            Kind::Folder => {
                self.dir.create_dir(to.on_disk())?;
                for (name, _) in self.children(from)? {
                    self.copy_tree(&from.join(&name), &to.join(&name), ctl)?;
                }
                Ok(())
            }
            Kind::File => self
                .dir
                .copy(from.on_disk(), &self.dir, to.on_disk())
                .map(|_| ()),
            _ => Ok(()),
        }
    }

    /// Bytes and number of files below `p`.
    #[must_use]
    pub fn usage(&self, p: &RelPath, skip: &str) -> Usage {
        let mut total = Usage { bytes: 0, items: 0 };
        for (name, m) in self.children(p).unwrap_or_default() {
            if p.as_str().is_empty() && name == skip {
                continue;
            }
            match m.kind {
                Kind::File => {
                    total.bytes += m.len;
                    total.items += 1;
                }
                Kind::Folder => {
                    let sub = self.usage(&p.join(&name), skip);
                    total.bytes += sub.bytes;
                    total.items += sub.items;
                }
                _ => {}
            }
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_leaves_the_root() {
        let outer = tempfile::tempdir().unwrap();
        let root = outer.path().join("root");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(outer.path().join("secret.txt"), "x").unwrap();
        let disk = Disk::open(&root).unwrap();
        for bad in ["../secret.txt", "a/../../secret.txt"] {
            assert!(disk.meta(&RelPath::root().join(bad)).is_err(), "{bad}");
        }
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(outer.path(), root.join("out")).unwrap();
            assert!(disk.meta(&RelPath::root().join("out/secret.txt")).is_err());
            assert_eq!(
                disk.meta(&RelPath::root().join("out")).unwrap().kind,
                Kind::Link
            );
        }
    }
}
