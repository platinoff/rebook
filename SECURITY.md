# Security — rebook

rebook is a local, single-user book tool: the previewer binds **loopback only**
(`127.0.0.1:8090`), your book content stays in gitignored local folders, and
nothing is uploaded anywhere. This file records the audit of 2026-12-18, what
was fixed, and the residual dependency risk with its plan. It contains no
exploit detail beyond the public advisories.

## Reporting

Open a GitHub issue at <https://github.com/platinoff/rebook/issues> (no
private book content in the report, please).

## Threat model in one paragraph

The realistic attacker supplies a file the author opens: a crafted EPUB/ZIP on
the shelf, a hostile font, a poisoned `book.json`/roster. The viewer reads
EPUB entries into memory by index (it never extracts an archive to disk, and
never uses the streaming extractor), chapter paths must stay inside the
project (`../` is rejected), the portable home refuses Windows system
directories, and downloads from the web service are slug-fenced to an exact
file whitelist. The optional AI assist adapter is off unless
`REBOOK_AI_ENDPOINT` is set, speaks plain HTTP to a local OpenAI-compatible
server, refuses `https://`, and never returns its token.

## Audit 2026-12-18 — fixed in this branch

Method: `cargo deny check advisories` (cargo-audit is not installed on the
audit host), source scans for secrets/`unsafe`/binds/`unwrap`.

- **`zip` 8.6.0 → 9.10.0.** The old version carried eight vulnerability
  advisories (RUSTSEC-2026-0367, -0368, -0369, -0429, -0545, -0546, -0547,
  -0548), all in archive-extraction paths. rebook never extracts archives to
  disk, which limited exposure, but the dependency is now on the fixed 9.x
  line regardless. The 9.x API adaptation is part of the same commit: entry
  names are fallible now, and invalid-UTF-8 entry names are refused instead
  of lossily decoded.
- **Yanked `pin-project-lite` 0.2.17 → 0.2.19** (transitive via axum/tokio).

## Residual risk — the genpdf/lopdf chain (plan, owner-gated)

One vulnerability advisory remains, plus a tail of unmaintained crates, all
arriving through one legacy dependency:

- `lopdf` 0.26 (RUSTSEC-2026-0187, stack overflow on deeply nested PDF
  objects; fixed upstream in ≥0.42) is pulled in by `genpdf` 0.2 (with
  `printpdf` 0.3) and mirrored as a dev-dependency that validates generated
  PDFs in tests.
- The same chain brings the unmaintained `chrono` (RUSTSEC-2026-0543),
  `encoding`, `lzw`, `rusttype`, `stb_truetype` and `stdweb` advisories.
  Measured 2026-12-18 (dependency-health band): `chrono` 0.4.45 has **zero
  direct usage** in rebook code (no `chrono` in `Cargo.toml`, 0 references
  in `src/`/`tests/`) — it arrives only transitively via `lopdf` 0.26.
  There is nothing to migrate to `jiff`/`time` here; chrono exits only
  with the genpdf/lopdf band below. No code change made for chrono alone.
- Exposure today: the genpdf interior engine is **legacy opt-in only**
  (`REBOOK_PDF_ENGINE=genpdf`); the default interior PDF path is rebook's own
  justified engine (`src/interior_pdf.rs` + own TTF subsetting in
  `src/ttf.rs`). The dev-dependency only parses PDFs rebook itself generated.
  Bumping the dev-dependency alone to lopdf 0.42 was evaluated and rejected:
  it adds ~42 packages to the lockfile and does not clear the production
  chain.
- **Plan (its own band, behaviour-changing, so owner-gated):** delete the
  legacy genpdf fallback and its size-comparison test, drop `genpdf` from
  `Cargo.toml`, and either drop the dev `lopdf` validator or move it to
  ≥0.42 with eyes open about the lockfile cost. That removes lopdf, printpdf
  and the whole unmaintained tail in one stroke. Until then, do not set
  `REBOOK_PDF_ENGINE=genpdf` on untrusted input, and do not feed foreign PDFs
  to the test validator.

## Other findings

- **Unbounded EPUB read:** the viewer loads every entry of a shelf EPUB into
  memory without a size cap. For the author's own books this is a feature
  (fast shelf); a crafted multi-GB-deflate archive could exhaust memory.
  A generous total cap is a candidate hardening band; not changed here to
  avoid breaking legitimately large illustrated books sight unseen.
- **Loopback is the perimeter:** there is no auth on the previewer because it
  never leaves `127.0.0.1`. Do not port-forward or reverse-proxy `:8090`
  without adding auth first — the Studio can write drafts and trigger builds.
- **AI endpoint is plain HTTP by design** (local servers only). Point it at
  localhost; the token would cross the wire in clear text anywhere else.

## Clean results

- **Secrets:** none in tracked files; no tracked `.env`/`*.pem`/`*.key`;
  author content (`book.json`, `chapters/`, `workspace/`) is gitignored.
- **`unsafe`:** zero in production code (two `unsafe` env mutations exist in
  tests only, edition-2024 style).
- **`unwrap`/`expect`:** 7 + 2 in production paths; the rest are in tests.
  No `panic!`/`todo!` in production paths.
- **Binds:** the only listener is `127.0.0.1:{port}`; the AI client refuses
  non-HTTP schemes and never leaks its endpoint URL or token in responses.
