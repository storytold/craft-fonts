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

/// Normalize an empty checkout directory path (e.g. `CRAFT_FONTS_DIR=""`) to `"."`.
fn normalize_checkout_dir(dir: &Path) -> &Path {
    if dir.as_os_str().is_empty() {
        Path::new(".")
    } else {
        dir
    }
}

/// Open `path`, verify it resolves inside `base`, and read from the same file handle.
fn read_confined_file(base: &Path, path: &Path) -> std::io::Result<Vec<u8>> {
    let mut file = std::fs::File::open(path)?;
    let canonical = std::fs::canonicalize(path)?;
    if !canonical.starts_with(base) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "font path escapes checkout directory",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // Confirm the opened handle is the same inode that `canonical` resolves to
        // without following symlinks, closing the open-vs-canonicalize window.
        let opened = file.metadata()?;
        let resolved = std::fs::symlink_metadata(&canonical)?;
        if opened.dev() != resolved.dev() || opened.ino() != resolved.ino() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "font path changed while opening",
            ));
        }
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut file, &mut bytes)?;
    Ok(bytes)
}

/// Read the manifest at `rel` (e.g. [`MANIFEST`]) in the checkout at `dir` and every font it lists.
///
/// # Errors
///
/// Returns `LoadError::Manifest` when the manifest is malformed and `LoadError::Io` when the
/// manifest or a listed font file cannot be read.
pub fn load_manifest(dir: &Path, rel: &str) -> Result<Vec<(Entry, Vec<u8>)>, LoadError> {
    let dir = normalize_checkout_dir(dir);
    let manifest = dir.join(rel);
    let text = std::fs::read_to_string(&manifest).map_err(|error| LoadError::Io {
        path: manifest,
        error,
    })?;
    let entries = parse_manifest(&text).map_err(LoadError::Manifest)?;
    let base = std::fs::canonicalize(dir).map_err(|error| LoadError::Io {
        path: dir.to_path_buf(),
        error,
    })?;
    entries
        .into_iter()
        .map(|e| {
            let path = dir.join(&e.file);
            read_confined_file(&base, &path)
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
    fn the_ninth_field_is_the_role() {
        let line = format!("A | B | f | Hans | OFL-1.1 | l | {} | s", "0".repeat(64));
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
    fn manifest_paths_must_be_safe_relative_paths() {
        let sha = "0".repeat(64);
        let line = |file: &str, licence_file: &str| {
            format!("A | B | {file} | Latn | OFL-1.1 | {licence_file} | {sha} | s")
        };

        for valid in ["fonts/foo/Foo-Regular.ttf", "fonts/foo/foo..bar.ttf", "f"] {
            assert!(
                parse_manifest(&line(valid, "fonts/foo/OFL.txt")).is_ok(),
                "{valid}"
            );
        }

        for unsafe_path in [
            "/etc/passwd",
            "//server/share/font.ttf",
            r"\etc\passwd",
            r"\\server\share\font.ttf",
            r"C:\Windows\Fonts\arial.ttf",
            "C:/Windows/Fonts/arial.ttf",
            "C:relative.ttf",
            "../escape.ttf",
            "fonts/../../escape.ttf",
            "fonts/a/../b.ttf",
            r"..\escape.ttf",
            "./fonts/a.ttf",
            "fonts/./a.ttf",
            "..",
            ".",
        ] {
            assert_eq!(
                parse_manifest(&line(unsafe_path, "fonts/foo/OFL.txt")),
                Err(ManifestError::UnsafePath {
                    line: 1,
                    field: "file",
                }),
                "file={unsafe_path:?}"
            );
            assert_eq!(
                parse_manifest(&line("fonts/foo/Foo-Regular.ttf", unsafe_path)),
                Err(ManifestError::UnsafePath {
                    line: 1,
                    field: "licence file",
                }),
                "licence_file={unsafe_path:?}"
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

    struct TempWorkspace(PathBuf);

    impl TempWorkspace {
        fn new(prefix: &str) -> Self {
            let root = std::env::temp_dir();
            let pid = std::process::id();
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            for attempt in 0u32..100 {
                let path = root.join(format!("{prefix}-{pid}-{nanos}-{attempt}"));
                match std::fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("creating temp workspace {}: {e}", path.display()),
                }
            }
            panic!("could not create unique temp workspace for {prefix}");
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempWorkspace {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn empty_checkout_dir_normalizes_to_dot() {
        assert_eq!(normalize_checkout_dir(Path::new("")), Path::new("."));
        assert_eq!(
            normalize_checkout_dir(Path::new("checkout")),
            Path::new("checkout")
        );
        let err = load_manifest(Path::new(""), "missing-manifest.txt").unwrap_err();
        assert!(matches!(
            err,
            LoadError::Io { ref path, .. } if path == Path::new("./missing-manifest.txt")
        ));
    }

    #[test]
    fn read_confined_file_reads_inside_and_rejects_outside() {
        let ws = TempWorkspace::new("craft-fonts-read-confined");
        let checkout = ws.path().join("checkout");
        let fonts_dir = checkout.join("fonts");
        std::fs::create_dir_all(&fonts_dir).unwrap();
        let inside = fonts_dir.join("ok.ttf");
        std::fs::write(&inside, b"ok").unwrap();
        let outside = ws.path().join("escape.ttf");
        std::fs::write(&outside, b"outside").unwrap();

        let base = std::fs::canonicalize(&checkout).unwrap();
        assert_eq!(read_confined_file(&base, &inside).unwrap(), b"ok");
        assert_eq!(
            read_confined_file(&base, &outside).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn load_manifest_rejects_traversal_entry() {
        let ws = TempWorkspace::new("craft-fonts-confinement");
        let checkout = ws.path().join("checkout");
        let fonts_dir = checkout.join("fonts");
        std::fs::create_dir_all(&fonts_dir).unwrap();
        let outside = ws.path().join("escape.ttf");
        std::fs::write(&outside, b"outside").unwrap();
        let manifest = format!(
            "A | B | ../escape.ttf | Latn | OFL-1.1 | fonts/OFL.txt | {} | s\n",
            "0".repeat(64)
        );
        std::fs::write(fonts_dir.join("manifest.txt"), manifest).unwrap();

        let err = load(&checkout).unwrap_err();
        assert!(matches!(
            err,
            LoadError::Manifest(ManifestError::UnsafePath {
                line: 1,
                field: "file",
            })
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
