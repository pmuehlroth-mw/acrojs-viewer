# Prior Art

> Descriptive, living document. Indexed BY CONCERN, not by project. Add
> entries whenever new references surface; gaps are fine.
>
> Tag each concern header with the one roadmap phase it feeds: `(Phase N)` for a
> roadmap P-number or `(feature: <slug>)` for a Features-table row (one tag, not
> both) — so `/loopkit:plan` can resolve "prior art for phase N" deterministically.

## PDF+JavaScript runtime engine (Phase 1)

The single most important technical decision: which engine renders the PDF and
executes the AcroForm/document JavaScript. The target document (MPMB's sheet)
issues 291+ Acrobat-API call sites, so the engine's Acrobat-JS coverage decides
feasibility.

### chromium/pdfium

- Path: `fxjs/cjs_app.cpp`, `fxjs/cjs_document.cpp`, `fxjs/cjs_field.cpp`,
  `fxjs/cjs_event.cpp`, `fxjs/cjs_util.cpp`, `public/fpdf_formfill.h`
- License: BSD-3-Clause (permissive) — bundles V8 (BSD)
- Verdict: **reuse — project base**
- Date: 2026-07-20
- Notes:
  - ADOPT: real V8 engine + the most complete open-source Acrobat-JS surface.
    Verified in source: `app` has execDialog/response/popUpMenu(Ex)/setInterval/
    setTimeOut/alert/beep/launchURL/mailMsg + runtimeHighlight; `Field` has all
    26 methods incl. setAction/buttonSetIcon/buttonGetIcon/buttonImportIcon;
    `Doc` has addField/removeField/getField/getNthFieldName/resetForm/
    calculateNow/print/submitForm. Compiles natively on Linux.
  - ADOPT: the `FPDF_FORMFILLINFO` embedder-callback model — the host app
    supplies alert/dialog/popup/launchURL/focus behaviour. This IS the viewer's
    core integration surface (see Phase 2).
  - AVOID (real gaps to shim later): `getTemplate` / `spawnPageFromTemplate` /
    `templates` property and `importDataObject`/`exportDataObject`/`getDataObject`
    are NOT registered — must be implemented in a shim. `runtimeHighlightColor`
    property missing. "Registered" ≠ Adobe-identical fidelity; validate behaviour
    against Adobe per API (Phase 3).

### mozilla/pdf.js

- Path: `src/scripting_api/`, `web/pdf_scripting_manager.js`
- License: Apache-2.0
- Verdict: avoid — as engine base
- Date: 2026-07-20
- Notes:
  - AVOID: Acrobat-JS support is intentionally a minimal, security-restricted
    subset (barely more than `app.alert`). Will not run MPMB's complex logic.
  - ADOPT (reference-only): its scripting_api is a clean reference for how a JS
    Acrobat shim maps to form fields, if we ever need shim design ideas.

### ArtifexSoftware/mupdf (mujs)

- Path: `source/pdf/pdf-js.c`
- License: AGPL-3.0 (copyleft) — licensing friction for our use
- Verdict: reference-only
- Date: 2026-07-20
- Notes:
  - AVOID: only partial form-calculation JS via mujs; not a full AcroJS host, and
    AGPL complicates distribution.

### code-industry Master PDF Editor

- Path: n/a (proprietary, closed source)
- License: proprietary
- Verdict: avoid
- Date: 2026-07-20
- Notes:
  - AVOID: runs natively on Linux with *some* AcroForm JS, but community-confirmed
    it does NOT execute MPMB's full logic. Proprietary → not extensible by us.
    Confirms that partial Acrobat-JS coverage is insufficient for MPMB.

## Interactive viewer / form-fill environment (Phase 2)

The host application around PDFium: renders pages, routes input to form fields,
and implements the `FPDF_FORMFILLINFO` callbacks so the JS engine's UI actions
have a real GUI.

### chromium/pdfium — pdfium_test / samples

- Path: `testing/pdfium_test.cc`, `samples/`
- License: BSD-3-Clause
- Verdict: reference-only
- Date: 2026-07-20
- Notes:
  - ADOPT: `pdfium_test` is a minimal reference embedder showing how to set up
    the form environment, load a doc, and drive rendering — a starting skeleton
    for our viewer's PDFium integration.
  - AVOID: it is a headless test harness, not an interactive editor — no input
    routing, no persistence, no dialog UI. Those we build.

## Acrobat-JS calc fidelity & gap-fill (Phase 3)

Whether PDFium's *registered* APIs behave like Adobe closely enough for MPMB's
calculations to produce correct values — and how to fill measured gaps.

### The target document — MPMB's Character Record Sheet (measured)

- Path: `selfcalc_charactersheet.pdf` (this repo) — 7 pages, 4176 fields, 1295
  fields with `/AA /C` calc scripts, calc order of 504, ~3.06M chars of
  document-level JS across 25 script blocks
- License: MPMB custom license (verify before redistributing any MPMB-derived
  content; we RUN the user's own file, we do not fork or redistribute the sheet)
- Verdict: reference-only (it is the compatibility target, not a dependency)
- Date: 2026-07-20
- Notes:
  - ADOPT: measured API-usage frequency defines the compatibility target and
    phase ordering — getField 625×, event.* 438×, field.value 316×, global.*
    289×, app.doc/info 128×, console 83×, app.alert 58×, resetForm 54×,
    buttonGetIcon 38× / buttonSetIcon 35×, setAction 33×, removeField 33×,
    execDialog 32×, templates 27×, launchURL 20×, runtimeHighlight 13×.
  - AVOID: attempting full 1:1 Adobe parity up front. "Rechnen + Anzeigen zuerst"
    — the calc core first; dialogs/icons/templates are later phases.

## Templates & dynamic pages (Phase 7)

MPMB spawns extra sheet pages (spell sheets, companions) via Acrobat templates —
a confirmed PDFium gap.

### Adobe Acrobat SDK — JS API reference (spawnPageFromTemplate / templates)

- Path: Acrobat JavaScript API Reference — Doc.spawnPageFromTemplate, Doc.getTemplate
- License: documentation (Adobe)
- Verdict: reference-only
- Date: 2026-07-20
- Notes:
  - ADOPT: authoritative spec of the exact template semantics our shim must
    reproduce (field renaming, page cloning, `bRename`, hierarchy).
  - AVOID: n/a — reference only.

## Save / load filled PDFs (Phase 4)

### chromium/pdfium — save API

- Path: `public/fpdf_save.h` (`FPDF_SaveAsCopy`, `FPDF_SaveWithVersion`)
- License: BSD-3-Clause
- Verdict: reuse
- Date: 2026-07-20
- Notes:
  - ADOPT: `FPDF_SaveAsCopy` writes the document keeping interactive form fields
    and their current values — exactly the MVP save requirement.
  - AVOID: flattening on save (would kill the automation); keep the form live.

## Visual fidelity: icons & runtime highlight (Phase 5)

### chromium/pdfium — Field icon + app highlight APIs

- Path: `fxjs/cjs_field.cpp` (`buttonSetIcon`, `buttonGetIcon`, `buttonImportIcon`),
  `fxjs/cjs_app.cpp` (`runtimeHighlight`)
- License: BSD-3-Clause
- Verdict: reuse
- Date: 2026-07-20
- Notes:
  - ADOPT: icon methods are registered — validate they render MPMB's button icons
    (77 call sites) faithfully.
  - AVOID (gap): `runtimeHighlightColor` property is absent — shim or ignore.

## Dialogs & menus (Phase 6)

### chromium/pdfium — IPDF_JSPLATFORM

- Path: `public/fpdf_formfill.h` (`IPDF_JSPLATFORM`: `app_alert`, `app_response`,
  `app_beep`, `Field_browse`, `Doc_mail`, `Doc_print`, `Doc_submitForm`)
- License: BSD-3-Clause
- Verdict: reference-only
- Date: 2026-07-20
- Notes:
  - ADOPT: `app_alert`/`app_response` embedder callbacks cover simple dialogs.
  - AVOID (gap): the platform struct has NO hook for `app.execDialog` /
    `popUpMenu` (MPMB's rich menus, 32×). **greenfield — no external prior art**
    for this shim: evaluate a patched PDFium build or a JS-level execDialog
    reimplementation; record the chosen approach in `COMPAT.md`.

## Import/export & packaging (Phase 8)

### AppImage / linuxdeploy + PDFium data objects

- Path: linuxdeploy (`linuxdeploy/linuxdeploy`), `public/fpdf_attachment.h`
- License: MIT (linuxdeploy) / BSD-3-Clause (pdfium)
- Verdict: reuse (packaging) / reference-only (data objects)
- Date: 2026-07-20
- Notes:
  - ADOPT: linuxdeploy bundles the Rust binary + `libpdfium.so` into a single
    portable AppImage — matches the "one installable artifact" success criterion.
  - AVOID (gap): `importDataObject`/`exportDataObject`/`getDataObject` are
    unregistered in PDFium JS; `fpdf_attachment.h` gives low-level embedded-file
    access to build the shim on. Used only ~4× by MPMB — low priority.

## Existence check — is building even justified? (reference)

### morepurplemorebetter/MPMBs-Character-Record-Sheet + "The Next Step" web app

- Path: https://github.com/morepurplemorebetter/MPMBs-Character-Record-Sheet ;
  https://www.flapkan.com/faq
- License: MPMB custom
- Verdict: reference-only
- Date: 2026-07-20
- Notes:
  - Context: MPMB officially supports ONLY Adobe Acrobat DC on Windows/macOS and
    is building its own non-Adobe web app ("The Next Step"). This makes a *full
    reimplementation* of the sheet redundant. Our project deliberately differs:
    we build a **generic Linux viewer/runtime that executes the existing PDF's
    JS**, not a reimplementation of MPMB — so it works today, offline, on Linux,
    for this and other Acrobat-JS PDFs.
  - AVOID: reimplementing the sheet's rules/content (the 3 MB of lists) — that is
    MPMB's domain and an explicit non-goal.
