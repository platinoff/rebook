# Rebook — HANDOFF (new session)

## Банда T8 2026-12-27 — cargo-deny 0.22.3 scope pin (Muse Linux)

- **Суть:** cargo-deny 0.22.0 звузив дефолт `advisories.unmaintained`
  з `all` до `workspace` і додав `unsound` з дефолтом `workspace`.
  У `deny.toml` тепер явно `unmaintained = "all"` + `unsound = "all"`
  з обґрунтуванням і піном інструмента 0.22.3
  (`cargo install cargo-deny --version 0.22.3 --locked`), як у GSV
  `a4022cc`, ORR_DESKTOP `3a1abde`, LinFS `0416ce2`. Політику не
  послаблено, нових ignore нема; наявні 6 ignore genpdf/lopdf ланцюга
  не чіпались.
- **Виміряно до/після (cargo-deny 0.22.3, обидва графи
  windows-gnu + linux-gnu):** до — `advisories ok, bans ok, licenses
  ok`, але 5 із 6 ignore звітували `advisory-not-detected` (крейти,
  які вони покривають, навіть не оцінювались через звужений дефолт);
  після — той самий `ok` на обох графах, `advisory-not-detected`
  5→0, **0 нових знахідок**, 0 помилок. Advisories лишаються частиною
  hard gate (`licenses bans advisories` у `cargo xtask gate`), на
  відміну від warn-only механіки попередніх T8 — тут послаблення не
  знадобилось.
- **Gate:** `cargo xtask gate` друкує версію cargo-deny проти піна
  0.22.3 і попереджає, якщо вона не пін (не фейлить). Контрактний
  тест `deny_toml_pins_advisory_scope_all` у
  `src/bin/rebook_xtask.rs` пінить обидва рядки політики і версію.
  SECURITY.md отримав T8-нотатку з цифрами до/після.
- **Gate цифрами (Linux, `RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`):**
  PASS **147.6s** — fmt PASS, clippy `--all-targets` PASS, тести
  **173/0/0** (172 + контрактний), deny PASS обидва графи
  (`cargo-deny 0.22.3 (pinned)`, `advisories ok, bans ok, licenses
  ok`; попередження тільки duplicate-crate warn за політикою
  `[bans]`). Ratio-аудиту в проєкті нема — не вигадано.
- **Межа:** Windows/MSYS2 тут не перевірявся. Приймання під Windows
  (MSYS2 bash): `unset RUSTUP_TOOLCHAIN`, `cd /s/rust/rebook`,
  `cargo deny --version` має дати 0.22.3 (інакше
  `cargo install cargo-deny --version 0.22.3 --locked`),
  `cargo xtask gate`.
- **Далі:** T8 лишилось 6 доступних проєктів екосистеми (poolAI,
  telenetis, llama-rs, rusty-engine, adoreble_wifi, gsv-fruttyfly).
  Owner-gate без змін: видалення genpdf-fallback (разом із ним піде
  весь список ignore), візуальна перевірка Topcoat default.

## 2026-12-22: Topcoat pages + default flip (feature `topcoat-ui`)

- `topcoat = "=0.12.1"` (optional, `tower`) behind feature `topcoat-ui`; **default ON since 2026-12-22** (`--no-default-features` keeps the legacy axum-only path).
- `src/topcoat_ui.rs`: Topcoat owns all five static pages - `/products`, `/kdp`, `/cover`, `/view3d`, `/studio`; the axum app stays mounted inside via `TowerRoute` for `/health`, the APIs and the viewer fallback. Each page reuses its `web::*_html()` helper (one source of truth) and re-emits the legacy head/body with the document's own `lang`.
- `web::serve_web`: `topcoat::serve` when the feature is on, `axum::serve` otherwise.
- Gate: fmt, clippy `-D warnings`, `cargo test` green in all three configs (172 default / 172 `--features topcoat-ui` / 169 `--no-default-features`). Parity tests: every page's legacy head/body verbatim, `/health` through the mount, and `/api/books` through the mount equals the axum response.
- Board `t-1797949487885793000` (pilot), `t-1797950098149684800` (all pages), `t-1797950437885943200` (flip). Next: owner visual check of the flipped app.

## 🔴 ПРИЙМАННЯ 2026-12-18 — Muse (Linux) → SubQ (Windows S:/rust)

Власник скаже: **«продовжуй згідно планів»** — це і є інструкція прийняти цю гілку.
Автор роботи нижче: **Muse у Linux** (2026-12-18), Windows-збірка НЕ перевірялась — її перевіряє **SubQ під Windows**.

- **Гілка:** `linux-port` поверх `master`; пуш у GitHub заблокований, доки власник не вибере репозиторії для GitHub App (403 Resource not accessible by integration). Коли гілка з'явиться на remote — `git fetch origin && git checkout linux-port`.
- **Коміти Muse (від бази до HEAD, без цього handoff-коміту):**
  - `08b0215` font discovery, TTF loca long format (PDF 1.2MB→~42KB), hermetic тести
  - `e622223` синтетичний loca short/long regression тест
  - `d484993` spine fallback тільки Linux, Windows семантика дослівно
  - `7c89306` zip 8.6→9.10 (8 vulnerability закрито), un-yank pin-project-lite
  - `d15d979` README/SVG/SECURITY
- **Що зроблено:** реальний TTF loca баг виправлено і покрито тестом; zip-security закрито; Windows семантика spine повернута під cfg.
- **Гейт на Linux (Muse):** 169/0 тестів, clippy 0, ratio 98.9% за каноном.
- **Ризики саме Windows-збірки:** long-loca тепер працює і на Windows — subset-розміри PDF можуть змінитись, звірити очима; font discovery на Windows-шляхах.
- **Наступні банди за планом:** lopdf/genpdf ланцюжок: видалення genpdf-fallback — рішення власника. Chrono (RUSTSEC-2026-0543) окремої міграції не потребує: 0 прямого використання в коді, тільки транзитивно через lopdf 0.26 — зникне разом із genpdf-бандою (оцінка 2026-12-18, деталі в SECURITY.md).

**Кроки приймання SubQ (MSYS2 bash, канон):**
```bash
export PATH="/c/Users/plati/.cargo/bin:$HOME/.cargo/bin:/ucrt64/bin:/usr/bin:$PATH"
unset RUSTUP_TOOLCHAIN  # rust-toolchain.toml пінить stable-x86_64-pc-windows-gnu; ${USER} в MSYS порожній
cd /s/rust/rebook
git fetch origin && git checkout linux-port && git status -sb
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
# ratio: канонічний loc-audit проєкту/GSV --stretch-96, де він є
git checkout master && git merge --no-ff linux-port
git push origin master && git branch -d linux-port && git push origin --delete linux-port
```

**Критерії готовності приймання:** MSYS2-гейт зелений на Windows, merge у базову гілку, гілку `linux-port` видалено локально й на remote, цей handoff оновлено одним рядком про merge (дата, merge-коміт). Якщо гейт червоний — не мерджити, зафіксувати першу помилку тут і окремою бандою фіксити; Windows-гілки коду не переписувати заради Linux.
**Не чіпати без власника:** RS27-5 рішення, owner-gate проєкти, секрети/`.env*`/`data/*`, `git add -A` заборонено.

---

- **Root**: `S:/rust/rebook` (Cargo project = repo root).
- **What it is**: small, strict **EPUB 3.2** book tool — plain Markdown → KDP-ready
  EPUB, local previewer on **port 8090**, every Kindle rule checked before export.
  100% Rust, MIT. Docs: [`README.md`](../README.md) ·
  [`PRODUCTION_GUIDE.md`](../PRODUCTION_GUIDE.md) ·
  [`CONCEPT.md`](./CONCEPT.md) · [`ROADMAP.md`](./ROADMAP.md) ·
  [`VULKAN_RESEARCH.md`](./VULKAN_RESEARCH.md) ·
  [`COLORING_CARS.md`](./COLORING_CARS.md) ·
  [`COLORING_PRODUCT_BAR.md`](./COLORING_PRODUCT_BAR.md);
  authoring rules live in `.cursor/rules/epub-kdp-guide.mdc` and
  `.cursor/rules/coloring-product-bar.mdc`.
- **Book sources**: `chapters/` + `book.json` (sample book); coloring paperback
  roster `samples/coloring-cars.json`; live author titles under `workspace/`
  (gitignored). Build: `cargo run -- build-epub` / `--book DIR coloring-kdp`.
- **Product bar (every new coloring / KDP paperback):** minimum **70** interior
  pages (prefer **~90**); same art/cover/copy quality as shipped titles; only
  **content presentation** changes per book. Details:
  [`COLORING_PRODUCT_BAR.md`](./COLORING_PRODUCT_BAR.md).
- **Latest work**: coloring pipeline supports `line_only`, `plates` 1/2/4,
  local `/kdp` Print Previewer with side page nav (UI is `include_str!` — rebuild
  + restart after UI edits). RB-40…55 + RB-62 software landed (one-plate front/
  back, name/place index). Author books stay local — never commit `workspace/`.
  Three KDP types = ebook / paperback / hardcover. Gate: fmt · clippy 0 ·
  **cargo test**.
- **Live server**: `127.0.0.1:8090` — UI is `include_str!`-embedded, so a rebuild
  is not live until restart. **bash-only helpers** (no PowerShell):
  `bash /s/rust/rebook/scripts/restart-server.sh` (kill+nohup start) and
  `scripts/rebuild-restart.sh` (kill, `cargo build`, start).
- **Dev plan / bands**: [`REBOOK_DEV_PLAN.md`](./REBOOK_DEV_PLAN.md);
  tickets on GSV board product `rebook` (hub `:9999`).
- **Kit registration**: row in
  [`S:/rust/GSV/docs/gsv/PRODUCTS.md`](../../GSV/docs/gsv/PRODUCTS.md).
- **Tests**: `cargo fmt -- --check` → `cargo clippy --all-targets` → `cargo test`.
- **NEXT pointer**: [`NEXT_SESSION_PROMPT.md`](./NEXT_SESSION_PROMPT.md).

- **Gate automation (2026-12-18, linux-port)**: `cargo xtask gate` (alias in
  `.cargo/config.toml` → `run --bin rebook_xtask --`, std-only
  `src/bin/rebook_xtask.rs`). Steps: `fmt --all -- --check` →
  `clippy --all-targets` → `test` → deny. Per-step timing, PASS/FAIL
  summary, non-zero exit on any failure. No loc-audit in this project —
  not invented. SubQ on Windows (MSYS2 bash): `unset RUSTUP_TOOLCHAIN`,
  `cd /s/rust/rebook`, `cargo xtask gate`.
- **deny.toml landed (2026-12-19, linux-port, Muse Linux)**: supply-chain
  policy modeled on GSV `deny.toml`, checked per graph
  (`x86_64-pc-windows-gnu` + `x86_64-unknown-linux-gnu`) as
  `licenses bans advisories` inside `cargo xtask gate` — deny is no
  longer SKIP where cargo-deny is installed (SubQ: `cargo deny --version`
  must succeed on Windows, else `cargo install cargo-deny`; without it
  the gate prints an honest SKIP and that is NOT acceptance). Licenses:
  MIT/Apache-2.0/BSD-3-Clause + actual companions (0BSD, BSL-1.0,
  Unlicense, Zlib, Unicode-3.0, CC0-1.0, MIT-0, IJG). Bans:
  multiple-versions warn, openssl/openssl-sys denied. Advisories: hard
  gate (no separate rustsec radar here); the only ignores are the six
  documented genpdf/lopdf-chain advisories (RUSTSEC-2026-0187 lopdf,
  RUSTSEC-2026-0543 chrono transitive-only, RUSTSEC-2021-0153 encoding,
  RUSTSEC-2020-0144 lzw, RUSTSEC-2021-0140 rusttype, RUSTSEC-2020-0020
  stb_truetype), each with a reason pointing at SECURITY.md; they exit
  with the owner-gated genpdf-fallback deletion band — do not delete
  genpdf without the owner, and do not add new ignores without the same
  documented justification. Any new advisory fails the gate.
- **OpenCode V1→V2 config (2026-12-20, linux-port, Muse Linux)**:
  кореневий `opencode.json` переведено у native V2 форму як GSV/LinFS/
  telenetis: `skills` масивом (був об'єкт `skills.paths`), MCP під
  `mcp.servers.gsv_mcp_openbot` (був напряму `mcp.gsv_mcp_openbot`).
  Значення і Windows-шляхи дослівно ті самі: instructions
  `S:/rust/GSV/AGENTS.md` → `AGENTS.md` → `docs/NEXT_SESSION_PROMPT.md`,
  skills `S:/rust/GSV/.agents/skills`, MCP stdio
  `S:/rust/GSV/target/live/gsv-mcp.exe --repo-root S:/rust/GSV`,
  `cwd` `S:/rust/GSV`. Локальних OpenCode-плагінів нема (`.opencode/`
  відсутній), код не чіпався, genpdf не видалявся (owner decision).
  Гейт Linux однією командою (`RUSTUP_TOOLCHAIN=stable-x86_64-unknown-linux-gnu`,
  `cargo xtask gate`): **PASS 9.5s** — fmt PASS, clippy PASS,
  тести **169/0**, deny PASS обидва графи (`advisories ok, bans ok,
  licenses ok`). SubQ при прийманні: MSYS2 `unset RUSTUP_TOOLCHAIN`,
  `cd /s/rust/rebook`, `cargo xtask gate`, перезапустити OpenCode
  (конфіг читається на старт) і перевірити skills + `mcp.servers`.
