//! The permissions and the owner of a file on the disk (a part of `Disk`, kept apart so that `disk.rs` stays under the line gate).
//!
//! Pattern: part of the `Disk` adapter over cap-std (a second `impl Disk` block, the same object).

use super::Disk;
use crate::relpath::RelPath;
use std::io;

impl Disk {
    /// Give the file `to` the permissions of the file `from` (an edited script keeps its executable bit).
    ///
    /// # Errors
    /// What the system says.
    pub fn copy_permissions(&self, from: &RelPath, to: &RelPath) -> io::Result<()> {
        let permissions = self.dir.metadata(from.on_disk())?.permissions();
        // only the permission bits 0o777 are copied: a file replaced by rename must not keep setuid, setgid or sticky (a write to such
        // a file makes the kernel clear them, a rename over it does not)
        #[cfg(unix)]
        let permissions = {
            use cap_std::fs::PermissionsExt as _;
            cap_std::fs::Permissions::from_mode(permissions.mode() & 0o777)
        };
        self.dir.set_permissions(to.on_disk(), permissions)
    }

    /// Whether the file at `p` belongs to the user this process runs as (Unix: the effective user id; elsewhere always true, the
    /// folder rules of the system carry it).
    ///
    /// # Errors
    /// What the system says.
    #[cfg_attr(not(unix), allow(clippy::unused_self, clippy::unnecessary_wraps))] // elsewhere the folder rules of the system carry it: always true
    pub fn owned_by_this_user(&self, p: &RelPath) -> io::Result<bool> {
        #[cfg(unix)]
        {
            use cap_std::fs::MetadataExt as _;
            let owner = self.dir.symlink_metadata(p.on_disk())?.uid();
            Ok(owner == rustix::process::geteuid().as_raw())
        }
        #[cfg(not(unix))]
        {
            let _ = p;
            Ok(true)
        }
    }
}
