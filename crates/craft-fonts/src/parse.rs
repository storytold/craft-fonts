//! The `fonts/manifest.txt` format, shared by `build.rs` and the library (`#[path]`-included by
//! both, so it has no dependencies). The same parser reads the opt-in `fonts/latin-manifest.txt`
//! and `fonts/simplified-chinese-manifest.txt`. Apps that read a manifest from their own
//! `build.rs` can copy this file.

/// One line of the manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Family name, as the font's own `name` table spells it (e.g. `Shippori Mincho`).
    pub family: String,
    /// Style within the family (e.g. `Regular`, `Bold`).
    pub style: String,
    /// Path of the font file, relative to the repository root.
    pub file: String,
    /// ISO 15924 script codes the font is meant for (e.g. `Jpan`, `Latn`).
    pub scripts: Vec<String>,
    /// SPDX licence identifier.
    pub licence: String,
    /// Path of the licence text, relative to the repository root.
    pub licence_file: String,
    /// Lower-case hex SHA-256 of the font file.
    pub sha256: String,
    /// Where the file came from (a pinned upstream URL).
    pub source: String,
    /// The optional 9th field: `ui` marks the interface face for a CJK script, which an app
    /// embeds after its build cuts it to the characters of the app's translation catalogs.
    pub role: Option<String>,
}

/// Why a manifest line could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestError {
    /// The line does not have the 8 `" | "`-separated fields (9 with a role).
    FieldCount { line: usize, found: usize },
    /// A field is empty.
    EmptyField { line: usize, field: &'static str },
    /// The SHA-256 is not 64 lower-case hex digits.
    BadSha256 { line: usize },
    /// The file or licence file is not a relative path under `fonts/`.
    BadPath { line: usize, field: &'static str },
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FieldCount { line, found } => write!(
                f,
                "manifest line {line}: expected 8 or 9 fields separated by \" | \", found {found}"
            ),
            Self::EmptyField { line, field } => {
                write!(f, "manifest line {line}: the {field} field is empty")
            }
            Self::BadSha256 { line } => write!(
                f,
                "manifest line {line}: sha256 must be 64 lower-case hex digits"
            ),
            Self::BadPath { line, field } => write!(
                f,
                "manifest line {line}: the {field} field must be a relative path under fonts/ with no .. component"
            ),
        }
    }
}

impl std::error::Error for ManifestError {}

const FIELDS: [&str; 8] = [
    "family",
    "style",
    "file",
    "scripts",
    "licence",
    "licence file",
    "sha256",
    "source",
];

/// Parse the whole manifest. Blank lines and `#` comments are skipped; line numbers are 1-based.
///
/// # Errors
///
/// Returns `ManifestError::FieldCount` when a line has neither eight nor nine fields,
/// `ManifestError::EmptyField` when a field is empty,
/// `ManifestError::BadSha256` when the digest is not 64 lower-case hexadecimal digits, and
/// `ManifestError::BadPath` when the file or licence file is not a relative path under `fonts/`.
pub fn parse_manifest(text: &str) -> Result<Vec<Entry>, ManifestError> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // Trimming the line takes the last separator's space, so it no longer splits there.
        if trimmed.ends_with('|') {
            return Err(ManifestError::EmptyField {
                line,
                field: "last",
            });
        }
        let fields: Vec<&str> = trimmed.split(" | ").map(str::trim).collect();
        let (base, role) = match fields.split_at_checked(8) {
            Some((base, [])) => (base, None),
            Some((base, [role])) => (base, Some(*role)),
            _ => (fields.as_slice(), None),
        };
        let [
            family,
            style,
            file,
            scripts,
            licence,
            licence_file,
            sha256,
            source,
        ] = base
        else {
            return Err(ManifestError::FieldCount {
                line,
                found: fields.len(),
            });
        };
        for (name, value) in FIELDS.iter().zip([
            family,
            style,
            file,
            scripts,
            licence,
            licence_file,
            sha256,
            source,
        ]) {
            if value.is_empty() {
                return Err(ManifestError::EmptyField { line, field: name });
            }
        }
        if sha256.len() != 64
            || !sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(ManifestError::BadSha256 { line });
        }
        for (field, path) in [("file", file), ("licence file", licence_file)] {
            if !under_fonts(path) {
                return Err(ManifestError::BadPath { line, field });
            }
        }
        out.push(Entry {
            family: (*family).to_string(),
            style: (*style).to_string(),
            file: (*file).to_string(),
            scripts: scripts
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            licence: (*licence).to_string(),
            licence_file: (*licence_file).to_string(),
            sha256: (*sha256).to_string(),
            source: (*source).to_string(),
            role: role.map(str::to_string),
        });
    }
    Ok(out)
}

/// Whether `path` starts with `fonts/`, names something in it and has no root, prefix or `..`
/// component, so joining it to the repository root stays in the fonts folder. A name ending in a
/// dot or a space is refused too: Windows drops those when it opens a path, so `.. ` is `..` there.
fn under_fonts(path: &str) -> bool {
    use std::path::{Component, Path};
    let parts: Vec<Component<'_>> = Path::new(path).components().collect();
    parts.len() > 1
        && parts.first() == Some(&Component::Normal(std::ffi::OsStr::new("fonts")))
        && parts.iter().all(|c| match c {
            Component::Normal(name) => name.to_str().is_some_and(|n| !n.ends_with(['.', ' '])),
            _ => false,
        })
}
