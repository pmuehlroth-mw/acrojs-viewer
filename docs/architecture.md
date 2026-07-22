# Architecture — acrojs-viewer

> Structural, living document — the most volatile artifact. Greenfield seed, not
> a final design. Update whenever a change alters components, boundaries, or flows.

## Component map

| Component | Responsibility |
| --------- | -------------- |
| `app` (eframe) | Top-level window, event loop, menus, modal host |
| `viewer` | Rasterize PDF pages via PDFium (`FPDF_FFLDraw`), blit bitmaps into egui, zoom/scroll |
| `input` | Route egui mouse/keyboard events to PDFium form API (`FORM_OnLButtonDown/Up`, `FORM_OnChar`, `FORM_OnKeyDown`, focus) |
| `ffi` (pdfium) | THE ONLY `unsafe` module: load `libpdfium` (V8), document load, form-fill env init, `FORM_*`, `IPDF_JSPLATFORM` callback struct, safe wrappers |
| `jsplatform` | Implement `IPDF_JSPLATFORM` callbacks (`app_alert`, `app_response`, `app_beep`, `Doc_mail`, `Doc_print`, `Doc_submitForm`, `Field_browse`, `Doc_gotoPage`) bridging engine → GUI |
| `shims` | Native reimplementations of missing Acrobat APIs (templates/`spawnPageFromTemplate`, `*DataObject`); one file per API group |
| `persistence` | Save/load filled PDFs (interactive form data preserved) |
| `compat` | Compatibility matrix tracking + support for the golden-value test harness |

## Boundaries

- Only `ffi` touches PDFium or `unsafe`. Every other component uses `ffi`'s safe
  API and never sees a raw pointer.
- `viewer` and `input` depend on `ffi`'s safe surface only.
- `jsplatform` callbacks run in the engine's call stack — they MUST NOT call egui
  directly. They post messages to a UI queue and (for modal calls like
  `app_alert`) block on a reply channel until the UI answers.
- `shims` operate at the document/JS layer during `ffi` setup; they do not depend
  on `app`/`viewer`.

## Key flows

1. **Startup:** load `libpdfium-v8` → `FPDF_LoadDocument` →
   `FPDFDOC_InitFormFillEnvironment` (with `FPDF_FORMFILLINFO` incl.
   `m_pJsPlatform`) → `FORM_OnAfterLoadPage` per page → document-level /
   OpenAction JS executes.
2. **Field edit:** egui input → `input` → `FORM_OnLButtonDown`/`FORM_OnChar` →
   PDFium runs the field's `/AA` Keystroke/Validate/Calculate scripts in calc
   order → PDFium marks pages dirty → `viewer` re-rasterizes affected pages →
   egui shows updated calculated values.
3. **`app.alert` from JS:** PDFium invokes `m_pJsPlatform->app_alert` →
   `jsplatform` posts a modal request to the UI queue → `app` renders the modal →
   the chosen button code returns to the engine.
4. **Save:** `persistence` writes the document (interactive form fields kept) to
   the chosen path; re-open restores values.

## Where new code goes

- New missing Acrobat API → `shims/<api_group>.rs`, register it, and update
  `COMPAT.md` in the same change.
- New UI interaction → `input` (event routing) or `app`/`viewer` (rendering).
- New raw PDFium call → add a safe wrapper in `ffi`, then call it from elsewhere.
- New engine → UI callback → `jsplatform`, always via the message queue.
- New golden field expectation → `tests/golden/` with its capture procedure.
