//! What a person reads when the files folder does not open at the start.
//!
//! Pattern: Adapter – the refusal of the provider (a code and a relative path) becomes the text object
//! `files.start.index-unreadable` of `texts/` (all languages inside), with the full path. Only the start says it: an answer over the
//! door keeps the short words of `refusal_of` and no path goes out.

use std::path::Path;

use fs_components_mf2::{Mf2Texts, NoDates, PackedBytes};
use fs_components_words::{Args, Env, TextId, Words, resolve};
use fs_files::refusal_of;
use fs_kernel_storage::Error;
use fs_rpc::CatalogFile;

/// The files an installed module has in its folder, with its packed words (installed below `texts/`). The list is generated.
pub(crate) const CATALOG: &[CatalogFile] = &include!("../data/catalog.rs");

/// The word of the start refusal for an id index that cannot be read.
pub const INDEX_UNREADABLE: &str = "files.start.index-unreadable";
/// The code the provider puts in front of this refusal, followed by the index file below the root and [`KEPT`].
const CODE: &str = "storage.index-unreadable: ";
const KEPT: &str = " is left as it is";

/// Why the folder below `root` did not open, in the language of the person of `env`; any other failure keeps its short words.
#[must_use]
pub fn open_problem(root: &Path, e: &Error, env: &dyn Env) -> String {
    let named = match e {
        Error::BackendFailed(why) => why
            .strip_prefix(CODE)
            .and_then(|rest| rest.split_once(KEPT)),
        _ => None,
    };
    let Some((file, _)) = named else {
        return refusal_of(e).detail().to_owned();
    };
    let files: Vec<(&str, &[u8])> = CATALOG.iter().map(|f| (f.name, f.bytes)).collect();
    let locale = resolve(None, None, env, &["en", "de"]).locale;
    // The provider writes `/` between the parts on every system; the person gets the path as the system writes it.
    let below = file.split('/');
    let path = below.fold(root.to_path_buf(), |path, part| path.join(part));
    let path = path.display().to_string();
    match Mf2Texts::from_files(&PackedBytes::new(&files), &locale, &NoDates) {
        Ok(texts) => texts
            .say(
                &TextId::new(INDEX_UNREADABLE),
                &Args::new().text("path", path),
            )
            .to_string(),
        Err(_) => refusal_of(e).detail().to_owned(),
    }
}
