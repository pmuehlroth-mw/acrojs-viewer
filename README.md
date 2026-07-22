# acrojs-viewer

A native Linux desktop viewer that opens a self-calculating Acrobat-JS PDF
(e.g. MorePurpleMoreBetter's D&D 5e Character Record Sheet), lets you fill its
form fields, and **executes the document's embedded JavaScript** so all
calculations run and display correctly — with no Adobe and no emulation.

Built on **PDFium + V8** (via `pdfium-render`) with an `egui`/`eframe` GUI.

> Why this exists: sheets like MPMB's rely on Adobe Acrobat's proprietary
> JavaScript engine and run only in Adobe Acrobat DC on Windows/macOS. This is a
> generic Acrobat-JS **runtime/viewer** for Linux — not a reimplementation of any
> one sheet.

## Status

Inception skeleton. See the roadmap for what's next.

## Docs

- `docs/vision.md` — what & why
- `docs/constitution.md` — tech stack & binding rules
- `docs/architecture.md` — components & flows
- `docs/prior-art.md` — engine landscape & compatibility target
- `docs/roadmap.md` — sequenced phases (MVP = Phases 1–4)
- `docs/workflow.md` — the loopkit operational contract
- `COMPAT.md` — Acrobat-JS compatibility matrix

## Develop

```bash
sudo apt install build-essential pkg-config   # one-time system prerequisites
./scripts/bootstrap.sh                         # per-checkout: fetch deps
./scripts/verify.sh                            # the per-iteration gate
```

> Note: `selfcalc_charactersheet.pdf` and any MPMB content are gitignored and
> never committed (licensing). Provide your own sheet locally.
