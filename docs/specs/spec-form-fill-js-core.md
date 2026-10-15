# Spec: Phase 2 — Interactive form-fill + JS execution core

> Created: 2026-07-22

Stand up the PDFium+V8 form-fill environment behind the `ffi` boundary so the
target sheet's document-level and field-level (`/AA`) JavaScript executes, route
`egui` input into the form fields, render field values form-aware, and surface
`app.alert` — so editing a field runs the sheet's calc scripts and dependent
fields visibly update. Value-fidelity vs Adobe is **Phase 3**; this phase proves
the machinery runs.

## Outcome

What is true when this work is done:

- [ ] Opening `selfcalc_charactersheet.pdf` initializes a PDFium form-fill
      environment and runs the document-level / OpenAction JavaScript **to
      completion with no process crash or hang**; every JS error is **captured
      and surfaced** by the diagnostics sink (never swallowed), and **no error
      originates from an in-scope (Phase 2/3) API**. An error from an out-of-scope
      API (Phase 5–8: `execDialog`, `templates`/`spawnPageFromTemplate`,
      `importDataObject`, …) is captured, surfaced, and **expected** — those APIs
      are deliberately not yet implemented — so it does not fail this outcome.
- [ ] The user can click a form field to focus it and type; the typed value is
      accepted by the field and rendered in place.
- [ ] Editing a driver field (e.g. an ability score) triggers that field's
      `/AA` Keystroke/Validate/Calculate scripts and **at least one dependent
      calculated field changes and re-renders** — demonstrating calc propagation
      in PDFium's calculation order. (That the value equals Adobe's is **Phase
      3**, not here.)
- [ ] `app.alert` invoked from the sheet's JS produces a user-visible modal and
      returns the chosen button code to the engine (mechanism resolved at the
      spec-acceptance gate; see Prior decisions).
- [ ] Pages render **form-aware** (`FPDF_FFLDraw`): widget appearances and
      current field values are drawn, and a page re-rasterizes after its fields
      change.
- [ ] `./scripts/verify.sh` passes, including a headless test that opens the
      sheet, asserts document JS ran to completion with no crash and no in-scope
      (P2/P3) API error, sets a known field, and asserts a dependent calculated
      field became non-empty / changed.
- [ ] `COMPAT.md` is updated for the Phase 2 rows (see Verification).

## Scope

### In scope

- **`ffi`: form-fill environment.** `FPDFDOC_InitFormFillEnvironment` with a
  fully-populated `FPDF_FORMFILLINFO` — **both** `m_pJsPlatform` **and** the
  non-JS `FFI_*` embedder callbacks (see Prior decisions: `FFI_Invalidate` is the
  dirty-page signal the re-raster relies on; timers are safe no-ops); run
  `FORM_OnAfterLoadPage` per page and the document JS / OpenAction actions
  (`FORM_DoDocumentJSAction`, `FORM_DoDocumentOpenAction`); clean teardown
  (`FPDFDOC_ExitFormFillEnvironment`) before document/library shutdown. Raw FFI
  via `PdfiumLibraryBindings` where `pdfium-render`'s high-level API is missing,
  all confined to `ffi` with safe wrappers.
- **`jsplatform`: `IPDF_JSPLATFORM` callbacks.** Implement `app_alert` (real,
  per the acceptance-gate decision) and provide **safe implementations** for the
  remaining callbacks the struct requires (`app_beep`, `app_response`,
  `Doc_mail`, `Doc_print`, `Doc_submitForm`, `Field_browse`, `Doc_gotoPage`) so
  no JS call into the platform crashes or hangs. Callbacks never touch `egui`
  directly (architecture boundary).
- **`viewer`: form-aware rendering.** Switch page rasterization to `FPDF_FFLDraw`
  (draw the form overlay/widget appearances on top of the page bitmap) and
  re-rasterize pages PDFium marks dirty after a field change.
- **`input`: event routing.** Map `egui` mouse/keyboard events to the form API
  (`FORM_OnLButtonDown`/`Up`, `FORM_OnMouseMove`, `FORM_OnChar`,
  `FORM_OnKeyDown`, focus), converting `egui` widget coordinates to PDF page
  coordinates; mark affected pages dirty to drive re-render.
- **`app`: modal host** for `app.alert` (the UI end of the callback), per the
  acceptance-gate mechanism.
- **Minimal JS diagnostics sink** in `ffi` so document-JS errors are observable
  and **tagged by originating API** (required to assert "no in-scope API error").
  Full `console.*` fidelity is Phase 3.
- **`COMPAT.md` update** in the same change (constitution rule).

### Out of scope

- **Calc fidelity vs Adobe** — proving values equal Adobe on the golden sample is
  **Phase 3**; this phase proves the calc *machinery* runs and propagates.
- **Save / load** filled PDFs — **Phase 4**.
- **Rich dialogs & menus** — `app.execDialog`, `app.popUpMenu`, `app.response`
  as an interactive text prompt, and `app.setTimeOut` scheduling — **Phase 6**
  (`app_response` gets only a safe default here; the `FFI_SetTimer`/`FFI_KillTimer`
  callbacks are wired as safe no-ops now).
- **Icons & runtime highlight** (`buttonSetIcon`/`GetIcon`, `runtimeHighlight`)
  — **Phase 5**.
- **Templates / dynamic pages** (`spawnPageFromTemplate`) — **Phase 7**;
  **import/export data objects** and **launchURL** — **Phase 8**.
- **`global.*` persistence** semantics beyond what doc-load JS needs to not
  error — fidelity is **Phase 3**.

## Constraints

Reference `docs/constitution.md` rather than restating it.

- All PDFium/V8 FFI (form-env init, `FORM_*`, the `FPDF_FORMFILLINFO` /
  `IPDF_JSPLATFORM` structs) lives in `ffi`; **no `unsafe` outside `ffi`**, and
  every `unsafe` block carries a `// SAFETY:` comment (constitution).
- **No `panic!`/`unwrap()`/`expect()` in the render or event loop** — input
  routing and the callback path are on that loop; errors flow through `Result`
  and surface as a user-visible message (constitution).
- `jsplatform` callbacks run **inside the engine's call stack** — they MUST NOT
  call `egui` directly; they use a UI queue / reply channel (architecture
  boundary). The concrete mechanism is set at the acceptance gate (Prior
  decisions).
- Each Acrobat-API shim/callback group lives in its own file, doc-commented with
  the Adobe JS API section it reproduces (constitution).
- Public functions ≤ 60 lines; source files ≤ 500 lines (constitution).
- `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` green
  (constitution quality gates).
- Prebuilt PDFium **with V8** only — never a Chromium-source build
  (constitution). `selfcalc_charactersheet.pdf` stays gitignored.
- PDFium is single-threaded per document; all calls for a document are
  serialized onto one owning thread (its concrete placement is the acceptance-
  gate threading decision).

## Prior art

- [Interactive viewer / form-fill environment (Phase 2)](../prior-art.md#interactive-viewer--form-fill-environment-phase-2)
  — `pdfium_test` / `samples` is the reference embedder skeleton for setting up
  the `FPDF_FORMFILLINFO` environment, running form actions, and form-aware
  rendering; we build the interactive input routing and modal UI it lacks.
- [PDF+JavaScript runtime engine (Phase 1)](../prior-art.md#pdfjavascript-runtime-engine-phase-1)
  — confirms the `FPDF_FORMFILLINFO` embedder-callback model is the core
  integration surface, and that `getField` / `event.*` / `field.value` are
  registered natively in PDFium (so Phase 2 wires them up, it does not shim them).
- [Dialogs & menus (Phase 6)](../prior-art.md#dialogs--menus-phase-6)
  — `IPDF_JSPLATFORM`'s `app_alert` / `app_response` embedder callbacks cover the
  simple dialog Phase 2 needs; the rich `execDialog` / `popUpMenu` gap (no
  default hook) is explicitly deferred to Phase 6.
- [Acrobat-JS calc fidelity & gap-fill (Phase 3)](../prior-art.md#acrobat-js-calc-fidelity--gap-fill-phase-3)
  — the measured API-usage frequencies define which APIs Phase 2 must make
  *executable*; validating they behave like Adobe is Phase 3, not here.

## Human prerequisites

Delivered/confirmed by the human at the spec-acceptance gate so the implement
loop runs uninterrupted:

- [ ] The user's own `selfcalc_charactersheet.pdf` present in the working
      directory (already present and gitignored — same file as Phase 1).
- [ ] **Conditional on the `app.alert` mechanism decision (Prior decisions):** if
      a native system dialog is chosen, the Linux dialog system library it needs
      (e.g. `libgtk-3-dev` / an `xdg-desktop-portal` backend) is installed and
      verified. If an in-app `egui` modal is chosen instead, no new system
      library is required (the Phase 1 GUI libs already cover it).
- No secrets, accounts, external services, or network access are required.

## Prior decisions

| Decision | Rationale | Date |
|---|---|---|
| Phase 2 proves the JS/calc **machinery** runs and propagates; **value fidelity vs Adobe is Phase 3**. The Phase 2 acceptance test asserts a dependent field *changes*, not that it equals an Adobe reference | Keeps Phase 2 reachable without a captured Adobe golden set (which Phase 3 owns); matches the roadmap's Phase 2/3 split and "calculate + display first" | 2026-07-22 |
| Use raw FFI (`PdfiumLibraryBindings`) inside `ffi` for the form-fill env and `FORM_*` calls where `pdfium-render`'s safe API is missing; keep all `unsafe` in `ffi` | Constitution allows raw FFI in `ffi` only; the form-env / JS-platform C API is fully reachable there (constitution tech stack) | 2026-07-22 |
| Render form-aware via `FPDF_FFLDraw` (Phase 1 used the plain page-render path); re-rasterize only pages PDFium marks dirty | Phase 1 decision log deferred `FPDF_FFLDraw` to Phase 2; dirty-only re-raster keeps the 7 heavy pages responsive | 2026-07-22 |
| Wire the **full** `IPDF_JSPLATFORM` struct now: `app_alert` real; the others (`app_beep`, `app_response`, `Doc_mail`, `Doc_print`, `Doc_submitForm`, `Field_browse`, `Doc_gotoPage`) get safe implementations/defaults so no JS call crashes | The sheet's doc-load JS may hit any of these; an unpopulated pointer or unhandled call would crash mid-load. Rich behavior for the deferred ones is Phases 6/8 | 2026-07-22 |
| Capture document-JS errors to a diagnostics sink in `ffi` (not full `console.*` fidelity), tagging each error's originating API so the in-scope (P2/P3) vs out-of-scope (P5–P8) partition is assertable | Phase 2 must *observe* that JS ran and distinguish an expected out-of-scope-API error from a real in-scope failure (see B1 in the Outcome); `console.*` fidelity is Phase 3 | 2026-07-22 |
| Populate the non-JS `FFI_*` members of `FPDF_FORMFILLINFO`, not only `m_pJsPlatform`: `FFI_Invalidate` (the dirty-page signal driving form-aware re-raster, per architecture flow #2), `FFI_GetPage`/`FFI_GetCurrentPage`/`FFI_GetRotation` (real), and `FFI_SetTimer`/`FFI_KillTimer` (safe no-ops — `setTimeOut` scheduling is Phase 6) | An unset callback the engine calls mid-load crashes; `FFI_Invalidate` is the mechanism the re-raster outcome depends on, so it cannot be implicit | 2026-07-22 |
| Headless calc-mechanics test: drive the value via `FORM_OnChar` + a kill-focus commit (`FORM_ForceToKillFocus`/set-focus-away) so PDFium runs the field's `/AA` calc in calc order — not a raw value poke; read the dependent field back via `FPDFAnnot_GetFormFieldValue`. The concrete driver→dependent field pair (an ability-score-type field → its modifier) is pinned in the test from the gitignored target sheet at implementation time | Exercises the real calc path (`pdfium_test` reference); asserting change/propagation is meaningful without an Adobe value (fidelity is Phase 3) | 2026-07-22 |
| **OPEN — engine-thread placement for the synchronous `app.alert` callback.** Architecture (§Boundaries) already fixes the *pattern*: jsplatform posts to a UI queue and blocks on a reply channel — which presupposes the engine runs **off** the egui UI thread. The genuinely-open part is only *where the engine thread lives / how the UI frame keeps pumping while the engine blocks* (PDFium calls `app_alert` synchronously mid-input; a single-thread `egui` app would deadlock the frame). | resolved at the spec-acceptance gate, within the architecture's queue+reply-channel pattern | — |

## Tracking

The decomposition into steps lives as GitHub issues, one per step, under the
Phase 2 milestone. This spec owns the design; the issues own progress.

- Milestone: created at the spec-acceptance gate (linked in `docs/roadmap.md`);
  `Depends on milestone: #1` (Phase 1 — the `ffi` document-load + viewer this
  phase builds on).
- Issues: created from this spec once merged (one per implementable step); the
  first issues depend on Phase 1's `ffi` and `viewer` issues.

## Verification

- [ ] `./scripts/verify.sh` passes (`fmt` + `clippy -D warnings` + `cargo test`,
      including the new headless form-fill/JS test).
- [ ] **[headless test]** Opening the sheet initializes the form-fill env and
      runs document / OpenAction JS to completion with **no crash or hang**; the
      sink shows **no in-scope (Phase 2/3) API error**. (Errors from out-of-scope
      Phase 5–8 APIs, if any, are captured and expected — they do not fail the
      test; the test enumerates the sink's out-of-scope errors so the
      in-scope/out-of-scope partition is evidence-based, not assumed.)
- [ ] **[headless test]** Setting a known driver field via `FORM_OnChar` +
      kill-focus commit and reading the dependent field via
      `FPDFAnnot_GetFormFieldValue` shows the dependent calculated field became
      non-empty / changed (mechanics, **not** an Adobe-value comparison).
- [ ] **[smoke]** In the running app: click a field, type, and see the value
      appear form-aware; edit an ability-score-type field and watch a dependent
      calculated field update on screen.
- [ ] **[smoke]** An `app.alert` from the sheet shows a modal and dismissing it
      returns control to the engine (per the chosen mechanism).
- [ ] **[smoke]** No crash / hang across load, edit, and alert on the JS-heavy
      sheet.
- [ ] `COMPAT.md` updated: `app.alert` moved from ⬜ to implemented; the note
      recorded that the form-fill env now *executes* `getField` / `event.*` /
      `field.value` / `calculateNow` (their ❔ fidelity check remains Phase 3).

## Risks and mitigations

| Risk | Mitigation |
|---|---|
| Synchronous `app_alert` deadlocks the UI thread | The acceptance-gate threading decision (Prior decisions) picks a mechanism that returns a button code without blocking a frame it also needs to render |
| PDFium raw handles are not `Send`/thread-safe | All per-document calls serialized on one owning thread; the threading decision fixes where that thread lives |
| Doc-level JS throws on load when it hits an out-of-scope API (`execDialog`/`templates`/`importDataObject`, per `COMPAT.md`) | Expected, not a failure: the sink tags the error's originating API; only an **in-scope (P2/P3)** API error fails the phase (see Outcome B1). Out-of-scope gaps are known and belong to later phases |
| A single such throw aborts the rest of doc-load JS | Confirm doc/OpenAction JS runs to completion regardless (PDFium isolates per-action errors); if an early out-of-scope throw were to abort in-scope calc, that surfaces as an in-scope failure and is caught by the headless test |
| `egui`→PDF coordinate mismatch mis-routes clicks | Derive the mapping from the same page-rect transform the `viewer` uses to blit; cover with the smoke test |
| Distinguishing "calc ran" from "calc correct" | Phase 2 asserts *change/propagation* only; Adobe-value fidelity is Phase 3's golden harness |
| `FPDF_FFLDraw` re-raster of 7 heavy pages is slow on every keystroke | Re-rasterize only PDFium-dirtied pages; reuse the Phase 1 per-(page,zoom) texture cache |

## Decision log

- 2026-07-22: Phase 2 is the calc/JS **core** — form-fill env, JS execution,
  input routing, form-aware render, and `app.alert`; value fidelity vs Adobe is
  deliberately deferred to Phase 3 so "the machinery runs" is reachable without a
  captured Adobe reference set.
- 2026-07-22: `docs/design.md` is absent, so the design phase is not enabled for
  this project; Phase 2 has UI surface (input + modal) but ships no separate
  design artifact (proportional — no design contract to satisfy).
- 2026-07-22: The full `IPDF_JSPLATFORM` struct is populated now (not just
  `app_alert`) because the sheet's doc-load JS can call any platform callback;
  deferred callbacks get safe defaults, real behavior arrives in Phases 6/8.
