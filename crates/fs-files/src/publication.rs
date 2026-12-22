//! The kind `Publication`: "this record is kept published here, in this format" (CUT-publication, slice 1: one file per publication).
//!
//! Pattern: Builder (a `KindSheet` resolved against the published base kinds, as the recipe sheet) – `Publication` extends `Object` and adds
//! only its own facts: the exported record, the format, the holder, the target (folder + file name), the revision last written, the digest
//! of the bytes WE last wrote, and the state (a named state object, never a branch). The conversion is the format package's, the bytes
//! are the files store's, the record's content is the source module's: none of them is in this kind. Facets and sets are listed in the
//! module's `commands.json` (explicit sets until the facet sheets exist). Texts of the labels are text objects `publication.<field>`.

use fs_types::{
    BaseKinds, BasicType, CheckedName as _, DescriptionProblem, FieldDescription, KindName,
    KindSheet, TypeDescription, TypeRegistry,
};

/// The module that owns the kind.
pub const PUBLICATION_PROGRAM: &str = "fs-files";
/// The words of the state of a publication (a state object each; the kind stores only the word).
pub const PUBLICATION_STATES: [&str; 3] = ["current", "rewritten", "stopped"];
/// The standard it maps to: none (our own kind; the mapping table says "none").
pub const PUBLICATION_STANDARD: &str = "none";

/// The kind `Publication`.
#[derive(Clone, Copy, Debug, Default)]
pub struct PublicationKind;

impl PublicationKind {
    /// The name of the kind.
    ///
    /// # Panics
    /// Never: `Publication` is a valid kind name.
    #[must_use]
    pub fn name() -> KindName {
        KindName::parse("Publication").expect("`Publication` is a valid kind name")
    }

    /// The sheet: the own fields only, with the parent named.
    ///
    /// # Errors
    /// What the description refuses (never for this sheet).
    pub fn sheet() -> Result<KindSheet, DescriptionProblem> {
        // The label key is the field name in kebab case (`targetName` -> `publication.target-name`).
        let field = |name: &str, basic| {
            let kebab: String = name
                .chars()
                .flat_map(|c| {
                    if c.is_ascii_uppercase() {
                        vec!['-', c.to_ascii_lowercase()]
                    } else {
                        vec![c]
                    }
                })
                .collect();
            FieldDescription::new(name, basic).label(&format!("publication.{kebab}"))
        };
        let own = TypeDescription::new(
            "Publication",
            PUBLICATION_PROGRAM,
            PUBLICATION_STANDARD,
            "publication",
        )
        .field(field("source", BasicType::Reference).required())
        .field(field("format", BasicType::Text).required())
        .field(field("owner", BasicType::Reference).required())
        .field(field("targetFolder", BasicType::Reference).required())
        .field(field("targetName", BasicType::Text).required())
        .field(field("revision", BasicType::Text).read_only())
        .field(field("baseDigest", BasicType::Text).read_only())
        .field(
            field("state", BasicType::Choice)
                .choices(&PUBLICATION_STATES)
                .required(),
        );
        Ok(KindSheet::new(own)?.extends(KindName::object()))
    }

    /// The kind resolved against the base kinds (the fields of `Object` first, then its own).
    ///
    /// # Errors
    /// What the resolving refuses (never for this sheet).
    pub fn registry() -> Result<TypeRegistry, DescriptionProblem> {
        let mut registry = TypeRegistry::new();
        registry.resolve(vec![Self::sheet()?], &BaseKinds)?;
        Ok(registry)
    }
}
