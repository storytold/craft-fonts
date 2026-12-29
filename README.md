craft-fonts
===========

<a href="https://sonarcloud.io/project/overview?id=storytold_craft-fonts"><img alt="Scanned by SonarCloud" src="https://img.shields.io/badge/Scanned_by-SonarCloud-4b9fd5?style=flat-square&logo=sonarqubecloud&logoColor=white"></a>

Reusable fonts for the Crafting Apps.

This library is meant to have the following:

1. Reusable font assets. These may be large files, and since we're using a separate repo for storing them,
   We're not afraid of potentially having to do a git reset to purge stale assets. It won't impact the other
   repos with core app and library functionality.

2. Additional cross-cutting Rust libraries for dealing with fonts. It's uncertain whether it's better to
   have code packages as individual repos as one classically does, or whether we should take a
   more "biology-inspired" approach of copying innovations between repos as a form of lateral code/information
   exchange.

## What's here

| Path | What |
|---|---|
| `fonts/` | The font files, one directory per family, each with its licence. |
| `fonts/ui/` | CJK interface faces with TrueType outlines, which apps cut to their own catalogs at build time (see below). |
| `fonts/manifest.txt` | Machine-readable list of the default fonts: family, style, file, scripts, licence, SHA-256, pinned source, and the role `ui` on the interface faces. |
| `fonts/latin-manifest.txt` | Opt-in Latin presentation catalog, same format without roles: 18 families and 58 faces (about 20.6 MiB). Not in the default `FONTS` or `embed` payload. |
| `fonts/simplified-chinese-manifest.txt` | Opt-in native-only Simplified Chinese row, same format without roles. Not in `FONTS` or the embed payload. |
| `fonts/monospace-manifest.txt` | Opt-in monospace faces for app interfaces, same format without roles: Droid Sans Mono (plain zero, Apache-2.0). Not in `FONTS`, `LATIN_FONTS` or either embed payload. |
| `tools/ui-sources` | Regenerates `fonts/ui/` and its manifest lines (Python, run with `uv`). |
| `ATTRIBUTION.md` | Authors, pinned sources and licences. |
| `crates/craft-fonts` | Rust: the default and opt-in Latin manifests as static tables, finding a checkout (`CRAFT_FONTS_DIR`), loading them, and `embed` / `embed-latin` features that compile the fonts in. |
| `crates/craft-fonts-tests` | Tests asserted on these fonts: checksums, licences, family/style names, Inter/Latin provenance and faces, Japanese/Korean/Hebrew/Devanagari/symbol coverage and outlines, codepoint coverage of the other Indian scripts, Armenian/Ethiopic/emoji/key-symbol coverage, static-face metadata, vertical-text (`vert`/`vrt2`) support, and that each interface face is TrueType, covers its script's basic characters and has the layout features it needs. |
| `docs/integration.md` | How an app uses craft-fonts as a fully optional build input. |

### Fonts

| Family | Styles | For | Licence |
|---|---|---|---|
| BIZ UDPGothic | Regular, Bold | Japanese UI text (sans) | OFL-1.1 |
| Shippori Mincho | Regular | Japanese document text (serif) | OFL-1.1 |
| BIZ UDMincho | Regular | Japanese document text (serif) | OFL-1.1 |
| Noto Sans CJK SC | Regular | Simplified Chinese UI and document text (sans) | OFL-1.1 |
| Noto Sans CJK TC | Regular | Traditional Chinese (Taiwan) UI and document text (sans) | OFL-1.1 |
| Noto Sans Arabic | Regular (variable: wdth, wght) | Arabic UI and document text (sans) | OFL-1.1 |
| Noto Sans Thai | Regular (variable: wdth, wght) | Thai UI and document text (sans) | OFL-1.1 |
| Noto Sans Lao | Regular (variable: wdth, wght) | Lao UI and document text (sans) | OFL-1.1 |
| Noto Sans Georgian | Regular (variable: wdth, wght) | Georgian UI and document text (sans) | OFL-1.1 |
| NanumGothic | Regular | Korean UI and document text | OFL-1.1 |
| Noto Sans Symbols | Regular (variable: wght) | UI key/modifier symbols (`⌃`, arrows) | OFL-1.1 |
| Noto Sans Symbols 2 | Regular | UI symbols (`✕`, `◀`, `✓`) | OFL-1.1 |
| Noto Sans Hebrew | Regular (static) | Hebrew UI and document text | OFL-1.1 |
| Noto Sans Devanagari | Regular (static) | Devanagari UI and document text | OFL-1.1 |
| Noto Sans Bengali | Regular (variable: wdth, wght) | Bengali UI and document text (sans) | OFL-1.1 |
| Noto Sans Gurmukhi | Regular (variable: wdth, wght) | Punjabi UI and document text (sans) | OFL-1.1 |
| Noto Sans Gujarati | Regular (variable: wdth, wght) | Gujarati UI and document text (sans) | OFL-1.1 |
| Noto Sans Oriya | Regular (variable: wdth, wght) | Odia UI and document text (sans) | OFL-1.1 |
| Noto Sans Tamil | Regular (variable: wdth, wght) | Tamil UI and document text (sans) | OFL-1.1 |
| Noto Sans Telugu | Regular (variable: wdth, wght) | Telugu UI and document text (sans) | OFL-1.1 |
| Noto Sans Kannada | Regular (variable: wdth, wght) | Kannada UI and document text (sans) | OFL-1.1 |
| Noto Sans Malayalam | Regular (variable: wdth, wght) | Malayalam UI and document text (sans) | OFL-1.1 |
| Noto Sans Armenian | Regular (variable: wdth, wght) | Armenian UI and document text (sans) | OFL-1.1 |
| Noto Sans Ethiopic | Regular (variable: wdth, wght) | Ethiopic (Amharic, Tigrinya) UI and document text (sans) | OFL-1.1 |
| Noto Color Emoji | Regular (COLRv1 colour vector glyphs) | Colour emoji | OFL-1.1 |
| Noto Emoji | Regular (variable: wght) | Monochrome emoji, the last emoji fallback | OFL-1.1 |
| Noto Sans Math | Regular | Math symbols; the return, tab and page key arrows (`↩`, `↵`, `⇥`, `⇤`, `⇞`, `⇟`) | OFL-1.1 |
| LXGW WenKai Lite | Regular (static) | Native-only opt-in Simplified Chinese fallback (Kai) | OFL-1.1 |

### Interface faces (`fonts/ui/`)

Each CJK script has one interface face, marked `ui` in the manifest. Apps embed it for interface
text through craft-libs' `craft-fonts-build`, whose `subset_to` cuts it to the characters of the
app's translation catalogs at build time: 2.7 MB (TextureCraft's catalogs) to 4.0 MB (VectorCraft's) for all five.
Text outside the catalogs (what users type, file names, font names) falls back to other fonts.

| Family | For | File | Source |
|---|---|---|---|
| Noto Sans SC UI | Simplified Chinese (`Hans`) | `fonts/ui/NotoSansSCUI-Regular.ttf`, 10.2 MB | Noto Sans SC Regular (`SubsetOTF`) |
| Noto Sans TC UI | Traditional Chinese, Taiwan forms (`Hant`) | `fonts/ui/NotoSansTCUI-Regular.ttf`, 6.9 MB | Noto Sans TC Regular (`SubsetOTF`) |
| Noto Sans HK UI | Traditional Chinese, Hong Kong forms (`Hant-HK`) | `fonts/ui/NotoSansHKUI-Regular.ttf`, 6.9 MB | Noto Sans HK Regular (`SubsetOTF`) |
| Noto Sans KR UI | Korean (`Kore`) | `fonts/ui/NotoSansKRUI-Regular.ttf`, 5.9 MB | Noto Sans KR Regular (`SubsetOTF`) |
| BIZ UDPGothic | Japanese (`Jpan`) | `fonts/biz-ud-pgothic/BIZUDPGothic-Regular.ttf`, 4.7 MB | the Regular above, unchanged |

The same Han character is drawn differently in mainland China, Taiwan, Hong Kong, Japan and Korea,
so each region has its own face.

The four Noto faces are the noto-cjk regional Regulars with their CFF outlines converted to
TrueType quadratics (cu2qu, within 1 font unit). They keep every glyph and layout feature (vertical
forms, `locl`) and are renamed "<family> UI". To regenerate them and their manifest lines:

```sh
tools/ui-sources   # downloads the pinned sources to ~/.cache/craft-fonts-src; same bytes on every run
```

### Latin presentation fonts (`fonts/latin-manifest.txt`, opt-in)

These are not part of the default `FONTS` table or `embed` payload. Apps opt in by reading the
second manifest in their own `build.rs` (see [`docs/integration.md`](docs/integration.md)).
The central catalog is 18 families, 58 faces, about 20.6 MiB (21,566,012 bytes of font files).
"Variable" means one variable-font file (weight axis, some also width or optical size) per
upright/italic.

| Family | Styles | For | Licence |
|---|---|---|---|
| Inter | Regular, Italic, SemiBold, Bold | UI and document text (sans) | OFL-1.1 |
| Carlito | Regular, Bold, Italic, Bold Italic | Metric-compatible with Calibri | OFL-1.1 |
| Caladea | Regular, Bold, Italic, Bold Italic | Metric-compatible with Cambria | OFL-1.1 |
| Liberation Sans | Regular, Bold, Italic, Bold Italic | Metric-compatible with Arial | OFL-1.1 |
| Liberation Serif | Regular, Bold, Italic, Bold Italic | Metric-compatible with Times New Roman | OFL-1.1 |
| Liberation Mono | Regular, Bold, Italic, Bold Italic | Metric-compatible with Courier New | OFL-1.1 |
| Source Sans 3 | Regular, Italic, Semibold, Bold | Presentation text (sans; Adobe-authored, catalog-only for these consumers) | OFL-1.1 |
| Source Serif 4 | Regular, Italic, Semibold, Bold | Presentation text (serif; Adobe-authored, catalog-only for these consumers) | OFL-1.1 |
| Montserrat | Variable, Italic Variable | Headings (geometric sans) | OFL-1.1 |
| Lato | Regular, Bold, Italic | Presentation text (sans) | OFL-1.1 |
| Open Sans | Variable, Italic Variable | Presentation text (sans) | OFL-1.1 |
| Roboto | Variable, Italic Variable | Presentation text (sans) | OFL-1.1 |
| Merriweather | Regular, Bold, Italic | Presentation text (serif) | OFL-1.1 |
| Playfair Display | Variable, Italic Variable | Headings (display serif) | OFL-1.1 |
| Poppins | Regular, Bold, Italic | Headings (geometric sans) | OFL-1.1 |
| Nunito Sans | Variable, Italic Variable | Presentation text (sans) | OFL-1.1 |
| Noto Sans | Regular, Condensed SemiBold | UI text (humanist sans; ChatCraft Neo's interface font); narrow UI labels, such as document tab titles | OFL-1.1 |
| Figtree | Regular, Italic, SemiBold, Bold, Variable | UI and document text (geometric sans; FigCraft's interface font) | OFL-1.1 |

The eight Adobe-authored Source Sans 3 / Source Serif 4 faces stay in this central catalog for
provenance and reuse. Native consumers that must not embed Adobe fonts filter those two families,
leaving the 49 permitted Latin faces; DeckCraft already filters them and FigCraft adds the same
family filter in its own build. The catalog and its hashes do not depend on any consumer filter.

### Monospace faces (`fonts/monospace-manifest.txt`, opt-in)

| Family | Styles | For | Licence |
|---|---|---|---|
| Droid Sans Mono | Regular (static) | Monospace counters and readouts: the zero is plain, no slash and no dot, where egui's Hack draws one | Apache-2.0 |

It is a separate manifest because Droid Sans Mono is not OFL: an app that embeds the default or the
Latin manifest must not receive it (its packaging ships `OFL.txt` files). An app that opts in reads
this manifest itself and ships `fonts/droid-sans-mono/LICENSE.txt` with the face. See
[`docs/integration.md`](docs/integration.md).

## How the apps use it

**Fully optional, never required.** The apps don't list craft-fonts in `Cargo.toml` (Cargo would
fetch it for every build). Building with `CRAFT_FONTS_DIR=<path to this checkout>` makes an app
embed fonts from `fonts/manifest.txt`; without it, the app builds and runs as before. Release
builds check out a pinned commit of this repo and set the option. Apps that explicitly opt in may
also read `fonts/latin-manifest.txt` (the full Latin catalog, filtered by the consumer) and, on
native builds only, `fonts/simplified-chinese-manifest.txt`, or `fonts/monospace-manifest.txt` (a
monospace face with a plain zero, Apache-2.0). None is in the default set; only the Chinese
manifest is native-only and must never enter a wasm allowlist. A consumer that may
not embed Adobe-authored faces filters `Source Sans 3` and `Source Serif 4` from the Latin rows.
See [`docs/integration.md`](docs/integration.md).

**Font assets for the Crafting Apps belong here**, not in the app repos: add the file, its licence,
a manifest line and an attribution row, and the tests check it. Put a Latin presentation face in
`fonts/latin-manifest.txt`, a monospace interface face in `fonts/monospace-manifest.txt`, and a face
that only some native consumers should embed in `fonts/simplified-chinese-manifest.txt`; none of
them belongs in the default `fonts/manifest.txt`.

## Develop

```sh
cargo test --workspace                       # all font assertions
cargo test -p craft-fonts --features embed   # the embedded bytes match the files
cargo test -p craft-fonts --features embed-latin  # same, for the opt-in Latin manifest
```

Code is MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`); each font keeps its own licence.
