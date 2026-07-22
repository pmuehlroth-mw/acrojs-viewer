# Vision — acrojs-viewer

> Normative. What and why only — no implementation detail. Keep to ~1 page;
> this file is permanently loaded via CLAUDE.md. No status marker — foundation
> docs carry none.

## Problem

Self-calculating TTRPG PDFs — above all MorePurpleMoreBetter's (MPMB's) D&D 5e
Character Record Sheet, and similar automated forms — depend on Adobe Acrobat's
proprietary JavaScript engine. They run **only** in Adobe Acrobat DC on Windows
or macOS. On Linux the automation is unusable without Windows emulation or a VM.
No native Linux application executes the full Acrobat form JavaScript of such a
sheet.

## Why now

- The user plays TTRPGs on Linux and is blocked from using their sheet today.
- PDFium (Chrome's engine, BSD-licensed, V8-based) has matured into the most
  complete open-source Acrobat-JS host and builds natively on Linux. Source-level
  verification shows it already registers the bulk of the APIs the target sheet
  uses; the remaining gaps are known and bounded (see `docs/prior-art.md`).
- Adobe never shipped a native Linux Reader, and MPMB's own non-Adobe web
  successor is not yet available. Nothing fills this gap today.

## Target users

- **Primary:** Linux TTRPG players who use self-calculating Acrobat-JS character
  sheets (especially MPMB) and want them to just work.
- **Secondary:** anyone on Linux who needs an Acrobat-JS-capable interactive PDF
  form viewer.

## Goal

A native Linux desktop application that opens a self-calculating Acrobat-JS PDF,
lets the user fill its form fields, and executes the document's embedded
JavaScript so all calculations run and display correctly — with no Adobe and no
emulation. Built on PDFium + V8, extended with the embedder callbacks and API
shims the target sheets require.

## USP / differentiation

The one thing this project does that the prior art does not: it **runs the
existing PDF's own JavaScript natively on Linux**. It is a generic
Acrobat-JS runtime/viewer, not a reimplementation of any one sheet's rules —
so it works today, offline, for this and other Acrobat-JS PDFs. The
differentiation evidence (PDFium chosen as base; pdf.js / MuPDF / Master PDF
Editor rejected; MPMB kept as reference-only compatibility target) lives in the
ADOPT/AVOID harvest in `docs/prior-art.md`.

## Success criteria

- Opens `selfcalc_charactersheet.pdf` and renders all 7 pages on Linux.
- Editing a form field updates dependent calculated fields to the **same values
  Adobe Acrobat produces**, validated on a defined sample set of representative
  fields (ability scores, skill modifiers, attack bonuses, HP).
- A filled sheet saves and re-opens with all values preserved.
- Runs on a mainstream Linux distribution from a single installable artifact,
  with no Adobe, Wine, or VM.
- The calc-critical API set (`getField`, `event`, `field.value`, `util`, `AF*`,
  `global`, `resetForm`) is verified against Adobe on the sample.

## Scope

### In

- Native Linux viewer application on PDFium + V8.
- Interactive AcroForm editing plus the `FPDF_FORMFILLINFO` form-fill callbacks.
- Execution of document-level and field-level (`/AA`) JavaScript in correct
  calculation order.
- Saving and loading filled PDFs.
- Progressive gap-fill in later phases: icons/highlight, dialogs/menus,
  templates/extra pages, import/export.

### Out

- Reimplementing MPMB's rules, content, or data lists.
- Windows/macOS builds (Linux is the point; any portability is incidental).
- PDF authoring/structure editing beyond what the sheet's JS itself requires.
- A web/browser version (native desktop is the target).

## Non-goals

- Not a general Adobe Acrobat clone — only the API surface real target sheets use.
- Not 100% Adobe parity on day one — "calculate + display first".
- Not a replacement for MPMB's own upcoming web app.
- Not redistributing MPMB content.
