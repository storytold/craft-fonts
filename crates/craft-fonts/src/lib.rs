//! The Crafting Apps' shared font assets.
//!
//! The fonts live in this repository's `fonts/` directory and are listed in two manifests with
//! the same format: `fonts/manifest.txt` (the default fonts) and
//! `fonts/latin-manifest.txt` (opt-in Latin presentation fonts). This crate exposes them
//! ([`FONTS`], [`LATIN_FONTS`]), finds a craft-fonts checkout at run time ([`dir_from_env`]), loads
//! fonts from one ([`load`], [`load_latin`]), and with the `embed` / `embed-latin` features
//! compiles them into the binary ([`embedded`]). `fonts/simplified-chinese-manifest.txt` is a
//! separate opt-in native-only manifest; it is not part of [`FONTS`], [`LATIN_FONTS`] or either
//! embed payload, and consumers or tests parse it with [`parse_manifest`].
//!
//! The apps do **not** depend on this crate: Cargo resolves even optional git dependencies, so a
//! dependency would make craft-fonts required for every build. Apps read `fonts/manifest.txt`
//! from their own `build.rs` when the `CRAFT_FONTS_DIR` build option is set; see
//! `docs/integration.md`. This crate is for tools and tests that can afford the dependency, and it
//! keeps the manifest format ([`parse_manifest`]) defined in one place.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]

mod parse;

use std::path::{Path, PathBuf};

pub use parse::{Entry, ManifestError, parse_manifest};

/// One font file from `fonts/manifest.txt` or `fonts/latin-manifest.txt`, known at compile time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Font {
    /// Family name, as the font's own `name` table spells it.
    pub family: &'static str,
    /// Style within the family (`Regular`, `Bold`, …).
    pub style: &'static str,
    /// Path of the font file, relative to the repository root.
    pub file: &'static str,
    /// ISO 15924 script codes the font is meant for.
    pub scripts: &'static [&'static str],
    /// SPDX licence identifier.
    pub licence: &'static str,
    /// Path of the licence text, relative to the repository root.
    pub licence_file: &'static str,
    /// Lower-case hex SHA-256 of the file.
    pub sha256: &'static str,
    /// Pinned upstream source.
    pub source: &'static str,
    /// `Some("ui")` for an interface face (see [`Entry::role`]).
    pub role: Option<&'static str>,
}

include!(concat!(env!("OUT_DIR"), "/manifest.rs"));

/// The main manifest, relative to a checkout.
pub const MANIFEST: &str = "fonts/manifest.txt";

/// The opt-in Latin presentation-font manifest (same format), relative to a checkout.
pub const LATIN_MANIFEST: &str = "fonts/latin-manifest.txt";

/// The role value of the interface faces: the CJK source faces an app embeds for its interface,
/// after its build cuts them to the characters of its translation catalogs.
pub const ROLE_UI: &str = "ui";

/// The fonts in [`FONTS`] meant for an ISO 15924 script (e.g. `"Jpan"`), in manifest order.
pub fn for_script(script: &str) -> impl Iterator<Item = &'static Font> + '_ {
    FONTS.iter().filter(move |f| f.scripts.contains(&script))
}

/// The compiled-in bytes of a font from [`FONTS`] (`embed` feature) or [`LATIN_FONTS`]
/// (`embed-latin` feature). `None` for any other value, or when its feature is off.
#[cfg(any(feature = "embed", feature = "embed-latin"))]
pub fn embedded(font: &Font) -> Option<&'static [u8]> {
    #[cfg(feature = "embed")]
    if let Some(i) = FONTS.iter().position(|f| f == font) {
        return EMBEDDED.get(i).copied();
    }
    #[cfg(feature = "embed-latin")]
    if let Some(i) = LATIN_FONTS.iter().position(|f| f == font) {
        return LATIN_EMBEDDED.get(i).copied();
    }
    None
}

/// The environment variable (and build option) naming a craft-fonts checkout.
pub const DIR_ENV: &str = "CRAFT_FONTS_DIR";

/// The craft-fonts checkout named by `CRAFT_FONTS_DIR`, if it is set and holds a manifest.
pub fn dir_from_env() -> Option<PathBuf> {
    let dir = PathBuf::from(std::env::var_os(DIR_ENV)?);
    dir.join(MANIFEST).is_file().then_some(dir)
}

/// Why fonts could not be loaded from a checkout.
#[derive(Debug)]
pub enum LoadError {
    /// A file could not be read.
    Io {
        path: PathBuf,
        error: std::io::Error,
    },
    /// The manifest is malformed.
    Manifest(ManifestError),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, error } => write!(f, "reading {}: {error}", path.display()),
            Self::Manifest(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {}

/// Read the main manifest of the checkout at `dir` and every font it lists, in manifest order.
///
/// # Errors
///
/// Returns `LoadError::Manifest` when the manifest is malformed and `LoadError::Io` when the
/// manifest or a listed font file cannot be read.
pub fn load(dir: &Path) -> Result<Vec<(Entry, Vec<u8>)>, LoadError> {
    load_manifest(dir, MANIFEST)
}

/// Read the Latin presentation-font manifest of the checkout at `dir` and every font it lists.
///
/// # Errors
///
/// Returns `LoadError::Manifest` when the manifest is malformed and `LoadError::Io` when the
/// manifest or a listed font file cannot be read.
pub fn load_latin(dir: &Path) -> Result<Vec<(Entry, Vec<u8>)>, LoadError> {
    load_manifest(dir, LATIN_MANIFEST)
}

/// Read the manifest at `rel` (e.g. [`MANIFEST`]) in the checkout at `dir` and every font it lists.
///
/// # Errors
///
/// Returns `LoadError::Manifest` when the manifest is malformed and `LoadError::Io` when the
/// manifest or a listed font file cannot be read.
pub fn load_manifest(dir: &Path, rel: &str) -> Result<Vec<(Entry, Vec<u8>)>, LoadError> {
    let manifest = dir.join(rel);
    let text = std::fs::read_to_string(&manifest).map_err(|error| LoadError::Io {
        path: manifest,
        error,
    })?;
    let entries = parse_manifest(&text).map_err(LoadError::Manifest)?;
    entries
        .into_iter()
        .map(|e| {
            let path = dir.join(&e.file);
            std::fs::read(&path)
                .map(|bytes| (e, bytes))
                .map_err(|error| LoadError::Io { path, error })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_table_matches(rel: &str, table: &[Font]) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join(rel)).unwrap();
        let entries = parse_manifest(&text).unwrap();
        assert_eq!(entries.len(), table.len(), "{rel}");
        for (e, f) in entries.iter().zip(table) {
            assert_eq!(
                (e.family.as_str(), e.style.as_str(), e.file.as_str()),
                (f.family, f.style, f.file)
            );
        }
    }

    #[test]
    fn the_manifest_parses_into_the_static_table() {
        assert_table_matches(MANIFEST, FONTS);
        assert!(for_script("Jpan").count() >= 1);
    }

    #[test]
    fn the_latin_manifest_parses_into_its_own_table() {
        assert_table_matches(LATIN_MANIFEST, LATIN_FONTS);
        assert!(!LATIN_FONTS.is_empty());
        // The two manifests are disjoint: apps that read only the main one must not change.
        for f in LATIN_FONTS {
            assert!(
                FONTS.iter().all(|g| g.file != f.file),
                "{} is in both manifests",
                f.file
            );
        }
    }

    #[test]
    fn malformed_lines_are_errors_not_panics() {
        assert_eq!(
            parse_manifest("a | b"),
            Err(ManifestError::FieldCount { line: 1, found: 2 })
        );
        let blank_style = format!("A |  | f | Jpan | OFL-1.1 | l | {} | s", "0".repeat(64));
        assert_eq!(
            parse_manifest(&blank_style),
            Err(ManifestError::EmptyField {
                line: 1,
                field: "style"
            })
        );
        assert_eq!(
            parse_manifest("A | B | f | Jpan | OFL-1.1 | l | XYZ | s"),
            Err(ManifestError::BadSha256 { line: 1 })
        );
        assert_eq!(parse_manifest("# comment\n\n"), Ok(Vec::new()));
    }

    #[test]
    fn paths_outside_the_fonts_folder_are_errors() {
        let line = |file: &str, licence_file: &str| {
            let sha = "0".repeat(64);
            format!("A | B | {file} | Latn | OFL-1.1 | {licence_file} | {sha} | s")
        };
        for file in [
            "fonts/../../etc/passwd",
            "/etc/passwd",
            "../a.ttf",
            "src/lib.rs",
            "fonts/.. /.. /secret.txt",
            "fonts/.. ./a.ttf",
            "fonts/a/A.ttf.",
        ] {
            assert_eq!(
                parse_manifest(&line(file, "fonts/a/OFL.txt")),
                Err(ManifestError::BadPath {
                    line: 1,
                    field: "file"
                }),
                "{file}"
            );
        }
        for licence_file in ["fonts/a/../../../OFL.txt", "/etc/passwd"] {
            assert_eq!(
                parse_manifest(&line("fonts/a/A.ttf", licence_file)),
                Err(ManifestError::BadPath {
                    line: 1,
                    field: "licence file"
                }),
                "{licence_file}"
            );
        }
        assert!(parse_manifest(&line("fonts/a/A.ttf", "fonts/a/OFL.txt")).is_ok());
    }

    #[test]
    fn the_ninth_field_is_the_role() {
        let line = format!(
            "A | B | fonts/a/A.ttf | Hans | OFL-1.1 | fonts/a/OFL.txt | {} | s",
            "0".repeat(64)
        );
        let roles = |text: &str| -> Vec<Option<String>> {
            parse_manifest(text)
                .unwrap()
                .into_iter()
                .map(|e| e.role)
                .collect()
        };
        assert_eq!(roles(&line), vec![None]);
        assert_eq!(roles(&format!("{line} | ui")), vec![Some("ui".to_string())]);
        assert_eq!(
            parse_manifest(&format!("{line} | ui | x")),
            Err(ManifestError::FieldCount { line: 1, found: 10 })
        );
        for unfinished in [format!("{line} | "), format!("{line} | ui | ")] {
            assert_eq!(
                parse_manifest(&unfinished),
                Err(ManifestError::EmptyField {
                    line: 1,
                    field: "last"
                })
            );
        }
    }

    #[test]
    fn a_missing_checkout_is_an_error() {
        assert!(matches!(
            load(Path::new("/nonexistent/craft-fonts")),
            Err(LoadError::Io { .. })
        ));
        assert!(matches!(
            load_latin(Path::new("/nonexistent/craft-fonts")),
            Err(LoadError::Io { .. })
        ));
    }

    #[cfg(any(feature = "embed", feature = "embed-latin"))]
    #[test]
    fn embedded_bytes_match_the_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        #[cfg(feature = "embed")]
        let main = FONTS;
        #[cfg(not(feature = "embed"))]
        let main: &[Font] = &[];
        #[cfg(feature = "embed-latin")]
        let latin = LATIN_FONTS;
        #[cfg(not(feature = "embed-latin"))]
        let latin: &[Font] = &[];
        for f in main.iter().chain(latin) {
            assert_eq!(
                embedded(f).unwrap(),
                std::fs::read(root.join(f.file)).unwrap().as_slice(),
                "{}",
                f.file
            );
        }
    }
}
