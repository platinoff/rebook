<p align="center">
  <img src="docs/assets/hero.svg" alt="rebook — EPUB 3.2 book tool. Markdown to KDP-ready EPUB, local previewer at 127.0.0.1:8090." width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-yellow.svg" alt="MIT"></a>
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/rust-100%25-orange?logo=rust" alt="Rust 100%"></a>
  <img src="https://img.shields.io/badge/live_viewer-127.0.0.1%3A8090-22d3ee" alt="Live viewer port 8090">
  <img src="https://img.shields.io/badge/EPUB_3.2-strict-c4a5ff" alt="Strict EPUB 3.2">
</p>

<h1 align="center">rebook — a small, strict EPUB 3.2 book tool</h1>

<p align="center">
  <b>From plain markdown to a KDP-ready EPUB</b> in one command, with a local previewer that double-checks every Kindle rule — and it is MIT, so you can <i>build your own book</i> exactly this way.
</p>

<p align="center">
  <a href="#-why-rebook">Why rebook</a> ·
  <a href="#-portable-binary">Portable binary</a> ·
  <a href="#-quick-start">Quick start</a> ·
  <a href="#-commands">Commands</a> ·
  <a href="#-the-sample-book">Sample book</a> ·
  <a href="#-kdp-check">KDP check</a> ·
  <a href="#-layout">Layout</a> ·
  <a href="#-license">License</a>
</p>

---

## Why rebook

rebook is a standalone **Rust** crate (`edition 2024`, `tokio`, `zip`) — no Python, no Node. You write chapters in markdown, it emits a strict EPUB **3.2** file, and a loopback viewer renders it the way a reader would, alongside a KDP-compliance report.

| | |
|---|---|
| **Markdown → EPUB** | `book.json` + `chapters/*.md` → a well-formed EPUB 3.2 (mimetype-first, valid OPF + nav TOC, escaped XHTML) |
| **Local previewer** | `view` → [http://127.0.0.1:8090/](http://127.0.0.1:8090/) — loopback only, multi-book shelf, dark theme, per-chapter pagination |
| **KDP gate** | `/check` flags forbidden constructs, unescaped `& < >`, missing TOC, and required entries — green/red list |
| **Out of the box** | ships a tiny MIT **sample book** under `samples/`, so a fresh clone runs `view` with zero setup |
| **Portable binary** | copy `rust_book` / `rust_book.exe` into any folder — `init` + your `book.json` + `chapters/`. No Cargo after the first build |
| **Your book stays local** | the author's real content is gitignored (`book.json`, `chapters/`) — only the tool and the sample are pushed |

The hero / flow tiles below are **SMIL SVG** (no JS). GitHub plays `<animate>` inside an `<img>`; that is why they move.

---

## Portable binary

The release executable is the whole app (UI is compiled in). A person who never clones this repo can still make their own book.

```text
your-folder/
├── rust_book.exe          # or rust_book on Linux/macOS
├── book.json              # your metadata
├── chapters/01.md …
├── cover.png              # optional
├── build/book.epub        # produced
└── workspace/drafts/      # Studio, created on first view
```

```bash
# 1. Put the binary in an empty folder (not System32 / Program Files).
# 2. Scaffold a book (or rust_book init --sample for the MIT demo):
rust_book init

# 3. Edit book.json + chapters/*.md, then:
rust_book build-epub
rust_book check
rust_book view --port 8090
```

Open [http://127.0.0.1:8090/](http://127.0.0.1:8090/). The server **binds loopback only**.

Drop extra `*.epub` files next to the binary (or under `books/`) — the shelf picks them up. Another project folder:

```bash
rust_book --dir D:/my-other-book init
rust_book --dir D:/my-other-book build-epub
rust_book --dir D:/my-other-book view
```

Same idea with `REBOOK_HOME`. The binary will not use a Windows system directory as its data home.

`book.json` shape:

```json
{
  "title": "My Book",
  "author": "Author Name",
  "edition": 1,
  "year": 2026,
  "format": "EPUB 3.2",
  "language": "en",
  "chapters": [
    { "number": 1, "title": "Chapter 1", "file": "chapters/01.md" }
  ]
}
```

Chapter `file` paths must stay inside the project (`../` is rejected).

From this repo the binary is `target/release/rust_book` (`cargo build --release`). Copy that file; you do not copy `src/` or `ui/`.

---

## 🚀 Quick start

<p align="center">
  <img src="docs/assets/quickstart.svg" alt="rebook pipeline: markdown -> build-epub -> check -> view :8090." width="100%">
</p>

**Canon shell is MSYS2 bash** on Windows (or any POSIX shell); the viewer binds only to `127.0.0.1`.

### 1. Build the release binary

```bash
cargo build --release
```

> On Windows, **stop the viewer before you rebuild** (`taskkill /F /IM rust_book.exe`). A running server locks the `.exe`, so `cargo build --release` finishes silently with the old binary on disk.

### 2. Preview the sample (no setup)

```bash
cargo run --release -- view --port 8090
```

Open [http://127.0.0.1:8090/](http://127.0.0.1:8090/). If no EPUB exists yet, `view` builds the bundled sample first.

### 3. Make it your book

Drop a `book.json` + `chapters/` into the project root and it takes over automatically:

```bash
cargo run --release -- build-epub   # -> build/rust_book.epub
cargo run --release -- check        # KDP rules report
cargo run --release -- view         # preview at 127.0.0.1:8090
```

---

## 🛠 Commands

| Command | What it does |
|---|---|
| `init` | Create `book.json` + `chapters/01.md` in the data home (`--sample` writes the MIT demo) |
| `build-epub` | Build a strict EPUB 3.2 from `book.json` + `chapters/` (or the bundled sample when none is present) |
| `md` | Render the whole book to a single markdown export (stays in sync with the EPUB source) |
| `check` | Validate the built EPUB: mimetype-first, required entries, OPF metadata, spine, nav TOC, escaped XHTML |
| `view` | Local KDP EPUB previewer server → [http://127.0.0.1:8090/](http://127.0.0.1:8090/) |
| `--dir` / `REBOOK_HOME` | Portable data folder (books, drafts, build). Refuses Windows system directories |
| `--book DIR` / `REBOOK_BOOK` | Local coloring book folder: `roster.json`, optional `listing.json` (KDP subtitle, description, keywords, categories, dedication), `art/*.png`. `coloring-kdp` writes to `DIR/build/kdp`. Keep it outside git |
| `coloring-brief [DIR]` | Art brief for the masters: file, view, body kind (`car` / `pickup` / `long-hood` / `cabover` from roster `kind`), target frame on a 2400×3200 canvas, custom build. Default `DIR/build/brief` |
| `coloring-lint` | KDP metadata lint: makes/models from the roster (plurals too), `listing.json` `deny`, "free"/bestseller/#1, max 7 keywords × 50 chars. `coloring-kdp` refuses to package while it fails |
| `convert` · `kdp` | Deprecated — KDP accepts a valid EPUB directly, no local AZW3/KFX step |

---

## 📖 The sample book

`samples/` is a tiny, deliberately trivial, **MIT-licensed** example (3 short chapters) that exercises every supported markdown form: headings, blockquotes, fenced code, inline `code`, emphasis, and strong. Because it is MIT, it is safe to commit alongside the tool — while your real book under `book.json` / `chapters/` stays private.

To run the sample explicitly instead of a local `book.json`, just remove (or temporarily rename) the root `book.json`.

---

## ✅ KDP check

The previewer’s `/check` (and the `check` command) lists every rule Kindle cares about and marks it **green** or **red**:

- `mimetype` is the **first** entry, itself uncompressed
- required entries (`META-INF/container.xml`, `toc.ncx` / `nav`, cover) are present
- OPF metadata: `dc:title`, `dc:creator`, `dc:language`, `dc:identifier`
- spine has ≥1 item, matches the manifest, TOC lists every chapter
- XHTML is escaped — no stray `&` `<` `>`, no `&amp;`-checked text; no `<script>` / `<iframe>`

When everything is green, the EPUB drops into **Kindle Direct Publishing** as-is.

---

## 🗂 Layout

```
rebook/
├── src/main.rs                 CLI: build-epub, md, check, view
├── src/viewer.rs               multi-book EPUB previewer server + shelf
├── src/lib.rs                  book loading, chapter metadata, word counts
├── src/epub.rs                 strict EPUB 3.2 generator + KDP checker
├── samples/                    MIT sample book (runs out of the box)
├── book.json, chapters/        YOUR book — gitignored, never pushed
├── docs/assets/                SMIL SVG for the GitHub README
└── LICENSE                     MIT
```

---

## 💡 Notes

- **Rust only.** No Python, no Java. The build is entirely `cargo`; the EPUB is written with the `zip` crate, no external tooling.
- **One commit per change.** This repo keeps a single history line, mirroring the same discipline the rest of the toolchain uses.
- **Loopback only.** `view` binds to `127.0.0.1` so the previewer is never exposed on the network.
- **Portable home.** Chapter paths cannot contain `..`. The previewer walks at most 6 directory levels and skips `target` / `.git` / `AppData`.

---

## Architecture

<p align="center">
  <img src="docs/assets/architecture.svg" alt="rebook architecture: book.json and markdown feed the EPUB 3.2 writer, KDP check and own PDF engine with TTF subsetting; KDP package out, local previewer on 127.0.0.1:8090." width="100%">
</p>

One crate, one binary (`rust_book`), UI compiled in with `include_str!`:

- `src/epub.rs` — strict EPUB 3.2 writer (mimetype-first, stored) + KDP checker,
  on the `zip` crate (9.x; entry names are validated, never extracted to disk).
- `src/interior_pdf.rs` + `src/pdfwriter.rs` + `src/ttf.rs` — rebook's **own**
  justified print-PDF engine: real word-space justification, per-book TrueType
  subsetting (own sfnt parser; both `loca` formats — short `u16×2` and long
  `u32` — are handled and regression-tested, since Times is short and
  Liberation/DejaVu/Noto are long). The legacy `genpdf` interior remains as an
  opt-in fallback (`REBOOK_PDF_ENGINE=genpdf`); see [SECURITY.md](SECURITY.md)
  for why it is slated for removal.
- `src/coloring_*.rs`, `src/shelf.rs`, `src/cover*.rs` — coloring-book/KDP
  paperback pipeline: roster → art checks → interior + full-wrap cover →
  deterministic zip package.
- `src/web.rs` + `src/viewer.rs` — loopback previewer/Studio/Print Previewer
  (Axum on `127.0.0.1:8090` only).
- `src/paths.rs` — portable data home (`--dir` / `REBOOK_HOME`), refuses
  Windows system directories; chapter paths cannot escape the project.

## Status

- Edition 2024, MIT. Gate: `cargo fmt -- --check` → `cargo clippy --all-targets`
  → `cargo test` (**169** tests green on the Linux port branch).
- Linux port: spine fallback is Linux-only, Windows semantics kept verbatim;
  Windows (MSYS2) remains the canonical authoring home.
- Coloring/KDP paperbacks follow the product bar in
  [`docs/COLORING_PRODUCT_BAR.md`](docs/COLORING_PRODUCT_BAR.md) (≥70 pages,
  prefer ~90); author books live outside git.

## Security

See [SECURITY.md](SECURITY.md) for the full audit. Short version: loopback-only
previewer, no archive extraction, content stays local; the `zip` dependency was
moved to the fixed 9.x line in the 2026-12-18 audit, and the one residual
advisory chain (legacy `genpdf`/`lopdf`) has a documented removal plan.

## Relation to GSV

rebook is a plugin of the [GSV ecosystem](https://github.com/platinoff/GSV):
GSV is the hub (vision server + workflow, `:9999`, tickets/board for rebook
bands), rebook is the standalone book tool that shares the canon — Rust-first,
one band = one commit, gate before merge — without copying the GSV kit.

---

## ❤️ Support / Donate

rebook is MIT and maintained in the open. If the tool saves you a session, here is how to keep it independent — pick whatever fits.

<p align="center">
  <a href="https://github.com/platinoff/rebook/stargazers"><img src="https://img.shields.io/badge/⭐_Star_the_repo-black?style=for-the-badge" alt="Star"></a>
  <a href="https://github.com/sponsors/platinoff"><img src="https://img.shields.io/badge/GitHub_Sponsors-ea4aaa?style=for-the-badge&logo=github-sponsors&logoColor=white" alt="GitHub Sponsors"></a>
</p>

| | |
|---|---|
| ⭐ **Star** | Free, and it actually helps people find the repo |
| 🐙 **[GitHub Sponsors](https://github.com/sponsors/platinoff)** | One-off or monthly · [github.com/sponsors/platinoff](https://github.com/sponsors/platinoff) |
| 💰 **Solana (SOL)** | `GcdgNtdE8NEk3z9sQ5jXv2tqguZjSYqPqNAtjsjPNJx8` |
| 🐛 **Issues** | Bugs and ideas: [github.com/platinoff/rebook/issues](https://github.com/platinoff/rebook/issues) |

---

## License

rebook is [MIT](LICENSE) © 2026 Artem Platinov. The tool and the bundled `samples/` example are free to reuse; your own book under `book.json` / `chapters/` remains your content.