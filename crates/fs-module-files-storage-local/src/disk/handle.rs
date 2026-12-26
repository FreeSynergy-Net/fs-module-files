//! What is asked of a file through its OPEN HANDLE, never again by its path: a path can be swapped for a link between two lookups, a handle cannot.
//!
//! Pattern: part of the `Disk` adapter over cap-std (a second `impl Disk` block, the same object): open once with the link NOT followed and judge
//! the kind by `fstat` on the handle; the owner, the number of hard links and the permission bits are then read from the same handle.

use super::Disk;
use crate::relpath::RelPath;
use cap_fs_ext::{FollowSymlinks, OpenOptionsFollowExt as _};
use cap_std::fs::{File, OpenOptions};
use std::io;

/// Whether `e` says that the path is a link that was not followed (Unix: `ELOOP` of `O_NOFOLLOW`).
#[must_use]
pub fn is_link_refusal(e: &io::Error) -> bool {
    #[cfg(unix)]
    {
        e.raw_os_error() == Some(rustix::io::Errno::LOOP.raw_os_error())
    }
    #[cfg(not(unix))]
    {
        let _ = e;
        false
    }
}

/// Whether the open file belongs to the user this process runs as (Unix: the effective user id; elsewhere always true, the folder rules of
/// the system carry it).
///
/// # Errors
/// What the system says.
#[cfg_attr(not(unix), allow(clippy::unnecessary_wraps))] // elsewhere the system says nothing: always true
pub fn owned_by_this_user(file: &File) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use cap_std::fs::MetadataExt as _;
        Ok(file.metadata()?.uid() == rustix::process::geteuid().as_raw())
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        Ok(true)
    }
}

/// The number of hard links of the open file (1 for a file with no other name; always 1 where the system does not say).
///
/// # Errors
/// What the system says.
#[cfg_attr(not(unix), allow(clippy::unnecessary_wraps))] // elsewhere the system says nothing: always 1
pub fn link_count(file: &File) -> io::Result<u64> {
    #[cfg(unix)]
    {
        use cap_std::fs::MetadataExt as _;
        Ok(file.metadata()?.nlink())
    }
    #[cfg(not(unix))]
    {
        let _ = file;
        Ok(1)
    }
}

/// What a failed open of the file `id` is called: a link that was not followed is `LinkNotFollowed`; a path that is no regular file any more
/// (a folder, a pipe or a device swapped in) is `NotFound`.
#[must_use]
pub fn open_error(e: &io::Error, id: &fs_kernel_storage::EntryId) -> fs_kernel_storage::Error {
    if is_link_refusal(e) {
        fs_kernel_storage::Error::LinkNotFollowed(id.clone())
    } else if e.kind() == io::ErrorKind::InvalidInput {
        fs_kernel_storage::Error::NotFound(id.clone())
    } else {
        crate::error::from_io(e, id)
    }
}

impl Disk {
    /// Open a REGULAR file for reading: a link is never followed (`is_link_refusal` says so), the kind is judged by `fstat` on the handle, so a
    /// path swapped for a folder, a pipe or a device between the listing and now is refused and a pipe never blocks the open.
    ///
    /// # Errors
    /// What the system says; `InvalidInput` when the handle is no regular file.
    pub fn open_file(&self, p: &RelPath) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).follow(FollowSymlinks::No);
        #[cfg(unix)]
        {
            use cap_std::fs::OpenOptionsExt as _;
            // NONBLOCK: a pipe swapped in does not block the open (the link is refused by `follow(No)`, which cap-std applies on every path)
            options.custom_flags(rustix::fs::OFlags::NONBLOCK.bits().cast_signed());
        }
        let file = self.dir.open_with(p.on_disk(), &options)?;
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Ok(file)
    }

    /// Create a NEW regular file for writing and open it: it never overwrites (the open fails when the name exists), a link at the
    /// name is not followed, and on Unix the file is private to the user (mode 0600).
    ///
    /// # Errors
    /// What the system says; `AlreadyExists` when the name is taken (also when it is a link).
    pub fn create_new_private(&self, p: &RelPath) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options
            .write(true)
            .create_new(true)
            .follow(FollowSymlinks::No);
        #[cfg(unix)]
        {
            use cap_std::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        self.dir.open_with(p.on_disk(), &options)
    }

    /// Give the file `to` the permissions of the open file `from` (an edited script keeps its executable bit).
    ///
    /// # Errors
    /// What the system says.
    pub fn copy_permissions_of(&self, from: &File, to: &RelPath) -> io::Result<()> {
        let permissions = from.metadata()?.permissions();
        // only the permission bits 0o777 are copied: a file replaced by rename must not keep setuid, setgid or sticky (a write to such
        // a file makes the kernel clear them, a rename over it does not)
        #[cfg(unix)]
        let permissions = {
            use cap_std::fs::PermissionsExt as _;
            cap_std::fs::Permissions::from_mode(permissions.mode() & 0o777)
        };
        self.dir.set_permissions(to.on_disk(), permissions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk_with_file() -> (tempfile::TempDir, Disk, RelPath) {
        let dir = tempfile::tempdir().expect("dir");
        std::fs::write(dir.path().join("a.txt"), b"one").expect("write");
        let disk = Disk::open(dir.path()).expect("open");
        (dir, disk, RelPath::root().join("a.txt"))
    }

    #[test]
    fn a_regular_file_opens_and_answers_from_its_handle() {
        let (_dir, disk, p) = disk_with_file();
        let file = disk.open_file(&p).expect("open");
        assert_eq!(link_count(&file).expect("links"), 1);
        assert!(owned_by_this_user(&file).expect("owner"));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_refused_at_the_open_and_named_as_a_link() {
        let (dir, disk, _p) = disk_with_file();
        std::os::unix::fs::symlink("a.txt", dir.path().join("l.txt")).expect("symlink");
        let err = disk
            .open_file(&RelPath::root().join("l.txt"))
            .expect_err("a link is not followed");
        assert!(is_link_refusal(&err), "{err:?}");
    }

    #[test]
    fn a_folder_is_no_regular_file() {
        let (dir, disk, _p) = disk_with_file();
        std::fs::create_dir(dir.path().join("d")).expect("dir");
        let err = disk
            .open_file(&RelPath::root().join("d"))
            .expect_err("a folder");
        // Windows refuses to open a folder as a file with PermissionDenied before the kind is looked at
        assert!(
            matches!(
                err.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::PermissionDenied
            ),
            "{err:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_pipe_swapped_in_is_refused_and_never_blocks_the_open() {
        let (dir, disk, _p) = disk_with_file();
        rustix::fs::mknodat(
            rustix::fs::CWD,
            dir.path().join("p"),
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::from_raw_mode(0o600),
            0,
        )
        .expect("mkfifo");
        let err = disk
            .open_file(&RelPath::root().join("p"))
            .expect_err("a pipe");
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[cfg(unix)]
    #[test]
    fn the_permissions_copied_are_the_bits_0o777_of_the_open_file() {
        use std::os::unix::fs::PermissionsExt as _;
        let (dir, disk, p) = disk_with_file();
        std::fs::write(dir.path().join("b.txt"), b"two").expect("write");
        std::fs::set_permissions(
            dir.path().join("a.txt"),
            std::fs::Permissions::from_mode(0o4750),
        )
        .expect("chmod");
        let file = disk.open_file(&p).expect("open");
        disk.copy_permissions_of(&file, &RelPath::root().join("b.txt"))
            .expect("copy");
        let mode = std::fs::metadata(dir.path().join("b.txt"))
            .expect("meta")
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o750);
    }

    #[test]
    fn a_failed_open_is_named_by_what_it_found() {
        let id = fs_kernel_storage::EntryId("x".to_owned());
        let not_regular = io::Error::new(io::ErrorKind::InvalidInput, "not a regular file");
        assert!(matches!(
            open_error(&not_regular, &id),
            fs_kernel_storage::Error::NotFound(_)
        ));
        #[cfg(unix)]
        {
            let link = io::Error::from_raw_os_error(rustix::io::Errno::LOOP.raw_os_error());
            assert!(matches!(
                open_error(&link, &id),
                fs_kernel_storage::Error::LinkNotFollowed(_)
            ));
        }
    }

    #[test]
    fn a_new_private_file_never_overwrites() {
        let (dir, disk, existing) = disk_with_file();
        let fresh = RelPath::root().join("shot.png");
        {
            use std::io::Write as _;
            let mut file = disk.create_new_private(&fresh).expect("create");
            file.write_all(b"png").expect("write");
        }
        assert_eq!(
            std::fs::read(dir.path().join("shot.png")).expect("read"),
            b"png"
        );
        let again = disk.create_new_private(&fresh).expect_err("exists");
        assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
        let over = disk.create_new_private(&existing).expect_err("exists");
        assert_eq!(over.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            std::fs::read(dir.path().join("a.txt")).expect("read"),
            b"one"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_new_private_file_is_mode_0600() {
        use std::os::unix::fs::PermissionsExt as _;
        let (dir, disk, _p) = disk_with_file();
        let fresh = RelPath::root().join("private.png");
        drop(disk.create_new_private(&fresh).expect("create"));
        let mode = std::fs::metadata(dir.path().join("private.png"))
            .expect("meta")
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn a_new_private_file_does_not_follow_a_link_at_its_name() {
        let (dir, disk, _p) = disk_with_file();
        std::os::unix::fs::symlink(dir.path().join("a.txt"), dir.path().join("link.png"))
            .expect("link");
        let refused = disk
            .create_new_private(&RelPath::root().join("link.png"))
            .expect_err("a link at the name");
        assert_eq!(refused.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            std::fs::read(dir.path().join("a.txt")).expect("read"),
            b"one"
        );
    }
}
