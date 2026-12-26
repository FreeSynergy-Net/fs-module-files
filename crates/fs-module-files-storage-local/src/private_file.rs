//! A NEW private file in a granted folder, for programs that write one file per take (a picture, a bundle).
//!
//! Pattern: Facade – one function over the same `cap-std` disk adapter the provider uses; the caller picks the name (and its random part).

use std::io;
use std::path::Path;

use crate::disk::Disk;
use crate::relpath::RelPath;

/// Create the file `name` directly inside `root` and open it for writing: created with `O_EXCL` and mode 0600 in ONE call (never create
/// then change the mode), never overwriting, a link at the name never followed. The name is ONE component: no separator, no `..`, not empty.
/// It never retries under another name: a taken name is `AlreadyExists` and the caller picks another (a new random part).
///
/// # Errors
/// `InvalidInput` for a name that is not one plain component; `AlreadyExists` when the name is taken (also by a link); what the system says.
pub fn create_new_private(root: &Path, name: &str) -> io::Result<std::fs::File> {
    let plain =
        !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0']);
    if !plain {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the name is not one plain component",
        ));
    }
    let disk = Disk::open(root)?;
    Ok(disk
        .create_new_private(&RelPath::root().join(name))?
        .into_std())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    #[test]
    fn a_name_is_made_once_and_the_second_try_is_refused() {
        let dir = tempfile::tempdir().expect("dir");
        let mut file = create_new_private(dir.path(), "0001_shot.png").expect("create");
        file.write_all(b"png").expect("write");
        drop(file);
        let again = create_new_private(dir.path(), "0001_shot.png").expect_err("taken");
        assert_eq!(again.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(
            std::fs::read(dir.path().join("0001_shot.png")).expect("read"),
            b"png"
        );
    }

    #[test]
    fn a_name_that_is_no_plain_component_is_refused() {
        let dir = tempfile::tempdir().expect("dir");
        for bad in ["", ".", "..", "a/b", "..\\x", "../x", "a\0b", "/abs"] {
            let e = create_new_private(dir.path(), bad).expect_err(bad);
            assert_eq!(e.kind(), io::ErrorKind::InvalidInput, "{bad:?}");
        }
    }
}
