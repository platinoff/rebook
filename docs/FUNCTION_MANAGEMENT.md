# rebook — FUNCTION_MANAGEMENT (симбіоз)

**Companion:** `S:/rust/GSV/docs/gsv/GSV_FUNCTION_MANAGEMENT.md` · [`GSV_ECOSYSTEM_SYMBIOSIS.md`](../../GSV/docs/gsv/GSV_ECOSYSTEM_SYMBIOSIS.md) · [`GSV_AGI_PATH.md`](../../GSV/docs/gsv/GSV_AGI_PATH.md)  
**Шар:** plugin (EPUB/KDP pipeline) · **Repo:** `https://github.com/platinoff/rebook` · **Branch:** `master`

## 1. Оголошені функції

| Функція | Модулі/шляхи | Статус | Примітка |
|---------|--------------|--------|----------|
| Markdown → EPUB 3.2 pipeline | core/src pipeline | active | Product runtime in rebook repo |
| KDP/coloring/raster engine | raster/coloring modules | active/dev | Keep heavy assets/data policy-compliant |
| CLI/xtask tooling | `xtask/`, CLI bins as present | active | Rust-first |

## 2. Звірка / gates

- Rust gates: `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings` (as applicable), `cargo test`.
- Book content/workspace artifacts are local-only per ecosystem policy; do not commit `rebook/**` book content from GSV sessions.

## 3. Дублі / межі (посилання на master §3)

- **D6/D7** per-repo gates/logging as applicable.
- GSV tracks tickets/canon; rebook owns EPUB/KDP product runtime.

## 4. Owner-рішення / наступні кроки

- Keep book/content assets out of GSV ticket noise; rebook book work stays local/owner-gated.
- Update skeleton when pipeline stages/formats change.
