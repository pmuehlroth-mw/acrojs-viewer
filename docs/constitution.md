# Constitution — acrojs-viewer

> Normative and binding. Every principle must be verifiable and specific.
> Keep to ~1 page; this file is permanently loaded via CLAUDE.md. No status
> marker — foundation docs carry none.

## Tech stack

| Area | Choice | Rationale |
| ---- | ------ | --------- |
| PDF + JS engine | PDFium **with V8**, prebuilt from `bblanchon/pdfium-binaries` (`pdfium-v8-linux-x64`) | Only complete OSS Acrobat-JS host; prebuilt avoids the Chromium/GN build |
| Host language | Rust (2021 edition) | Memory safety over heavy FFI/callback glue; single binary; `cargo` test harness |
| PDFium binding | `pdfium-render` + raw FFI (`PdfiumLibraryBindings`) where the high-level API is missing | Mature binding; the raw C API (form-fill env, JS platform) is fully reachable |
| GUI | `egui` / `eframe` | Immediate-mode; simplest path to blit PDFium bitmaps and forward input to `FORM_On*`; distro-independent |
| JS UI callbacks | `IPDF_JSPLATFORM` + custom native shims | `app.alert/response/beep/mail/print` → GUI; shim the engine gaps (`spawnPageFromTemplate`, `*DataObject`) |
| Packaging | Cargo → AppImage (Flatpak later) | One installable artifact on any mainstream distro |
| Tests | `cargo test` + a golden harness comparing computed field values to an Adobe reference JSON | Success criterion is "same values as Adobe" — requires a captured golden set |

## Architecture principles

- All PDFium/V8 FFI is confined to a single `ffi` module (crate). No `unsafe`
  appears anywhere else in the codebase.
- Every `unsafe` block carries a `// SAFETY:` comment stating the invariant.
- No `panic!`, `unwrap()`, or `expect()` in the render/event loop; errors flow
  through `Result` and surface as a user-visible message.
- Public functions are ≤ 60 lines; source files are ≤ 500 lines (split otherwise).
- Each Acrobat-API shim lives in its own file named after its API group, with a
  doc comment citing the Adobe JS API spec section it reproduces.
- No network access except an explicit, user-triggered `launchURL`.
- The compatibility target (which Acrobat APIs must work, per phase) is tracked
  in a single `COMPAT.md` matrix; every gap-fill updates it in the same change.

## Conventions

- rustfmt default formatting; `cargo clippy` must pass with `-D warnings`.
- One architectural component = one module, named to mirror `docs/architecture.md`.
- snake_case modules/functions; types in UpperCamelCase (Rust standard).
- Golden fixtures under `tests/golden/`, each with a documented capture procedure
  (which field, expected value, how it was read from Adobe Acrobat).

## Quality gates

- `cargo fmt --check`, `cargo clippy -D warnings`, and `cargo test` all green.
- The app builds and launches, and loads `selfcalc_charactersheet.pdf` without
  crashing.
- Golden calc tests pass for the field set the current phase covers.

## Don'ts

- Don't reimplement MPMB's rules, content, or data lists.
- Don't build PDFium from Chromium source — use the prebuilt V8 binary, unless a
  concrete gap forces a patched build (e.g. `app.execDialog`, in the dialog phase).
- Don't add Windows/macOS-specific code paths.
- Don't commit `selfcalc_charactersheet.pdf` or any MPMB content to the repo —
  it is gitignored (licensing; we run the user's own file, we do not redistribute).
- Don't place `unsafe` FFI outside the `ffi` module.

## Tech debt (brownfield only)

| Deviation | Where | Plan |
| --------- | ----- | ---- |
| `app.execDialog` / `popUpMenu` have no default `IPDF_JSPLATFORM` embedder hook in stock PDFium | JS UI callbacks | Dialog phase: evaluate a patched PDFium build or a JS-level `execDialog` shim; record outcome in `COMPAT.md` |
| `spawnPageFromTemplate` / `templates` / `*DataObject` unregistered in PDFium JS | Engine gap | Template/import phases: implement native shims |
