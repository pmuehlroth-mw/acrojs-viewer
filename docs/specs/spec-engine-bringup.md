# Spec: Phase 1 — Engine bring-up & page rendering

> Created: 2026-07-22

Stand up the PDFium+V8 engine on Linux behind the `ffi` boundary and render every
page of a self-calculating Acrobat-JS PDF in a native `egui`/`eframe` window —
read-only, no form interaction or JS execution yet.

## Outcome

What is true when this work is done:

- [ ] `./scripts/bootstrap.sh` downloads a **pinned** prebuilt PDFium (V8) for
      `linux-x64` into `vendor/` with checksum verification, and `cargo build`
      links against it.
- [ ] Running the app on `selfcalc_charactersheet.pdf` opens a native window and
      renders **all 7 pages**, scrollable, each at correct aspect ratio.
- [ ] Basic view controls work: scroll through all pages, fit-width default, and
      zoom in/out; the current page / page count is visible.
- [ ] The app loads the ~3 MB-JS sheet **without crashing** — no document-level
      or field JS is executed in this phase (read-only render).
- [ ] `./scripts/verify.sh` passes, including a headless test that opens the PDF
      and asserts a 7-page count and a non-empty rendered bitmap for page 1.

## Scope

### In scope

- Add the `pdfium-render` dependency; wire `scripts/bootstrap.sh` to fetch the
  pinned `pdfium-v8-linux-x64` archive into `vendor/` (tag + sha256), and load
  that library at runtime.
- `ffi` module: initialize the PDFium library binding from the vendored library,
  open a document from a path, and expose a **safe** API for page count and
  per-page rasterization (to an RGBA buffer). All PDFium access is confined here.
- `viewer` + `app`: an `eframe` window that rasterizes pages via `ffi` and blits
  them into `egui`; vertical scroll across all pages; fit-width plus zoom
  in/out; a page/opage-count indicator.
- PDF path from a CLI argument, defaulting to `./selfcalc_charactersheet.pdf`
  in the working directory.
- A headless (`cargo test`) test opening the sheet and asserting 7 pages + a
  non-empty page-1 bitmap.

### Out of scope

- AcroForm interaction, the `FPDF_FORMFILLINFO` form-fill environment, and any
  document/field JavaScript execution — **Phase 2**.
- Calculation fidelity vs Adobe — **Phase 3**. Save/load — **Phase 4**.
  Icons/highlight, dialogs, templates, import/export — **Phases 5–8**.
- A graphical file-open dialog (CLI arg + default suffices for this phase; see
  Prior decisions).
- Text selection, search, printing, annotations.

## Constraints

Reference `docs/constitution.md` rather than restating it.

- All PDFium binding/loading lives in the `ffi` module; **no `unsafe` outside
  `ffi`** (constitution). `pdfium-render`'s high-level API is safe Rust; drop to
  raw FFI only inside `ffi` and only if a needed call is missing.
- GUI is `egui`/`eframe`; engine is prebuilt PDFium **with V8** — never a
  Chromium-source build (constitution tech stack + Don'ts).
- Public functions ≤ 60 lines; source files ≤ 500 lines (constitution).
- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` must be green
  (constitution quality gates).
- `selfcalc_charactersheet.pdf` stays gitignored — never committed.

## Prior art

- [PDF+JavaScript runtime engine (Phase 1)](../prior-art.md#pdfjavascript-runtime-engine-phase-1)
  — PDFium is the chosen base; `pdfium-render` exposes the binding and the raw
  `PdfiumLibraryBindings`. Prebuilt V8 binary from `bblanchon/pdfium-binaries`.
- [Interactive viewer / form-fill environment (Phase 2)](../prior-art.md#interactive-viewer--form-fill-environment-phase-2)
  — `pdfium_test`/`samples` is the reference embedder skeleton for PDFium setup
  and rendering (forms themselves are Phase 2; only the load+render setup is
  relevant here).

## Human prerequisites

Delivered/confirmed by the human at the spec-acceptance gate so the implement
loop runs uninterrupted:

- [x] System build toolchain present: `build-essential`, `pkg-config`
      (installed and verified 2026-07-22).
- [x] System libraries `eframe` needs on Linux (X11/Wayland/GL) installed and
      verified 2026-07-22 (`xkbcommon` 1.6.0, `wayland-client` 1.22.0, `x11`
      1.8.7, `xi` 1.8.1, `gl` 1.2). Install recipe for a fresh machine:
      `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxi-dev
      libgl1-mesa-dev`.
- [x] The user's own `selfcalc_charactersheet.pdf` present in the working
      directory for the smoke test (present; gitignored).
- Rust toolchain (`rustc`/`cargo` + `clippy`/`rustfmt`) is pinned by
  `rust-toolchain.toml` and sourced by the scripts — not a per-milestone human
  prerequisite.
- No secrets, accounts, or external services required.

## Prior decisions

| Decision | Rationale | Date |
|---|---|---|
| Render via `pdfium-render`'s high-level page-render API; raw FFI deferred to Phase 2 | Simplest correct path; keeps `unsafe` out until the form-fill env genuinely needs it (constitution) | 2026-07-22 |
| Pin the PDFium binary by release tag + sha256 in `bootstrap.sh`, version matched to the `pdfium-render` crate's supported ABI | Reproducible builds; constitution "prebuilt, not source" | 2026-07-22 |
| Vendored library lives under `vendor/` (gitignored); bootstrap is idempotent | Keeps the ~big `.so` out of git; fresh worktrees re-fetch | 2026-07-22 |
| Render visible pages on demand rather than all 7 eagerly | 7 heavy pages; avoids a slow first paint | 2026-07-22 |
| PDF path via CLI argument, default `./selfcalc_charactersheet.pdf`; graphical file-open dialog deferred to a later phase | Accepted at the spec-acceptance gate; fastest path to "renders all 7 pages", dialog is polish | 2026-07-22 |

## Tracking

The decomposition into steps lives as GitHub issues, one per step, under the
Phase 1 milestone. This spec owns the design; the issues own progress.

- Milestone: created at the spec-acceptance gate (linked in `docs/roadmap.md`).
- Issues: created from this spec once merged (one per implementable step).

## Verification

- [ ] `./scripts/verify.sh` passes (fmt + clippy + the 7-page headless test).
- [ ] **[smoke]** App launches on `selfcalc_charactersheet.pdf` and renders all
      7 pages at correct aspect ratio.
- [ ] **[smoke]** Scroll reaches page 7; fit-width and zoom in/out behave; page
      indicator tracks the view.
- [ ] **[smoke]** No crash / hang loading the JS-heavy sheet (JS not executed).

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| `pdfium-render` ABI mismatch with the pinned PDFium binary | Pin the binary version to the crate's documented supported range; bootstrap verifies the sha256 |
| `eframe` fails to build/run for missing system libs | Listed as a human prerequisite; bootstrap warns on missing `pkg-config`/`cc` |
| 7 heavy pages render slowly on first paint | Render visible pages on demand; cache rasterized textures per (page, zoom) |
| Vendored `.so` not found at runtime | `ffi` loads from an explicit `vendor/` path with a clear error message if absent |

## Decision log

- 2026-07-22: Phase 1 is read-only rendering only; the form-fill environment and
  any JS execution are deliberately deferred to Phase 2 so "renders all 7 pages"
  is reachable without the calc engine.
- 2026-07-22: Render path — Phase 1 uses PDFium's plain page-render path (not the
  form-aware `FPDF_FFLDraw` that `docs/architecture.md`'s `viewer` eventually
  targets); `FPDF_FFLDraw` arrives with the form-fill environment in Phase 2.
- 2026-07-22: `bootstrap.sh` downloading the PDFium binary from GitHub is a
  build/setup-time fetch; the constitution's "no network except launchURL" rule
  governs app runtime, so there is no conflict.
- 2026-07-22: PDF-path UX resolved at the acceptance gate — CLI arg + default,
  file-open dialog deferred (collapses the earlier open/out-of-scope duplication).
- 2026-07-22 (#3): The PDFium binding is initialized once as a process-global
  singleton (`OnceLock`, serialized by a `Mutex` guard) because `pdfium-render`
  permits only one binding per process; documents borrow it for `'static`. This
  keeps the `ffi` API free of self-referential lifetimes and, since the
  high-level render API is safe Rust, the module contains **no `unsafe`** in
  Phase 1.
- 2026-07-22 (#3): `ffi` is exposed via a new `src/lib.rs` library crate
  (`pub mod ffi`) so both unit tests and later integration tests (the #6 headless
  render test) can reach the safe surface; the binary (`main.rs`) stays a
  skeleton until #4 wires the `eframe` window.
- 2026-07-22 (#3): `ffi` safe surface — `Document::open(path) -> Result<Document>`,
  `Document::page_count() -> usize`, `Document::render_page(index, target_width)
  -> Result<RgbaImage>` where `RgbaImage { width, height, pixels: Vec<u8> }` is
  RGBA8; errors flow through a custom `FfiError` enum (no `unwrap`/`expect`/`panic!`
  on the load/open/render path).
- 2026-07-22 (#4): GUI shell is `eframe`/`egui` `0.31` (default features — glow
  renderer + x11/wayland backends the human prerequisites list). Two new modules
  wire it per `docs/architecture.md`: `app` (window, status bar, error host) and
  `viewer` (page stack). `main.rs` stays thin — parse the first positional CLI
  arg (default `./selfcalc_charactersheet.pdf`), launch eframe.
- 2026-07-22 (#4): On-demand render — every page's rectangle is laid out inside a
  vertical `ScrollArea` (cheap, so scroll extent is correct), but a page is only
  rasterized via `ffi::render_page` once `ui.is_rect_visible` is true; the
  resulting `TextureHandle` is cached in a `HashMap` keyed by `(page index,
  render width)` so it is not re-rasterized each frame and #5's zoom can extend
  the key. A fixed `RENDER_WIDTH` (1000 px) is used for Phase 1; fit-width/zoom
  controls are #5.
- 2026-07-22 (#4): Aspect ratio — a page's true `height/width` is learned when it
  is first rasterized and cached; until then a US-Letter-portrait fallback lays
  it out, and a repaint is requested on first render so the on-screen page always
  shows the correct aspect ratio. No JS/form path is touched (read-only render);
  a render failure is drawn in place and never crashes the event loop.
