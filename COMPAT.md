# Acrobat-JS Compatibility Matrix

> The single tracker for which Acrobat JavaScript APIs the target sheet uses,
> how PDFium covers them, and our status. Every gap-fill updates this file in the
> same change (constitution rule). Usage counts measured from
> `selfcalc_charactersheet.pdf` (MPMB's D&D 5e Character Record Sheet):
> 7 pages, 4176 fields, 1295 calc scripts, ~3.06M chars of JS.

Status legend: ✅ native (PDFium) · 🔶 embedder callback needed · 🔧 shim needed ·
❔ fidelity unverified · ⬜ not started

| API | Uses | PDFium | Status | Phase |
| --- | ---: | ------ | ------ | ----- |
| `getField` | 625 | ✅ registered | ❔ verify | 2/3 |
| `event.*` (value/rc/target) | 438 | ✅ registered | ❔ verify | 2/3 |
| `field.value` get/set | 316 | ✅ registered | ❔ verify | 2/3 |
| `global.*` | 289 | ✅ registered | ❔ verify | 3 |
| `this.info` / doc props | 128 | ✅ registered | ❔ verify | 3 |
| `console.*` | 83 | ✅ registered | ❔ verify | 3 |
| `app.alert` | 58 | ✅ + 🔶 `app_alert` | ⬜ | 2 |
| `resetForm` | 54 | ✅ registered | ❔ verify | 3 |
| `buttonGetIcon` | 38 | ✅ registered | ⬜ | 5 |
| `app.viewerVersion/type/platform` | 38 | ✅ registered | ❔ verify | 3 |
| `buttonSetIcon` | 35 | ✅ registered | ⬜ | 5 |
| `field.setAction` | 33 | ✅ registered | ❔ verify | 7 |
| `doc.removeField` | 33 | ✅ registered | ❔ verify | 7 |
| `app.execDialog` | 32 | ✅ registered, 🔶 **no default hook** | 🔧 | 6 |
| `getTemplate` / `templates` / spawn | 27 | ❌ unregistered | 🔧 | 7 |
| `app.launchURL` | 20 | ✅ + 🔶 | ⬜ | 8 |
| `runtimeHighlight` | 13 | ✅ (`runtimeHighlightColor` ❌) | ⬜ | 5 |
| `util.printf/scand` | 12 | ✅ registered | ❔ verify | 3 |
| `calculateNow` | 7 | ✅ registered | ❔ verify | 2 |
| `app.setTimeOut` | 7 | ✅ registered | ❔ verify | 6 |
| `numFields` / `getNthFieldName` | 11 | ✅ registered | ❔ verify | 7 |
| `color.*` | 6 | ✅ registered | ❔ verify | 3 |
| `AF*` format fns | 5 | ✅ registered | ❔ verify | 3 |
| `buttonImportIcon` / `importIcon` | 4 | ✅ registered | ⬜ | 5 |
| `importDataObject` / `exportDataObject` | 4 | ❌ unregistered | 🔧 | 8 |
| `doc.addField` | 1 | ✅ registered | ❔ verify | 7 |
| `app.popUpMenu` | 1 | ✅ registered, 🔶 | 🔧 | 6 |

## Confirmed engine gaps (PDFium JS not registered)

- `Doc.getTemplate` / `Doc.spawnPageFromTemplate` / `templates` property → shim (Phase 7)
- `Doc.importDataObject` / `exportDataObject` / `getDataObject` → shim (Phase 8)
- `app.runtimeHighlightColor` property → shim or ignore (Phase 5)
- `app.execDialog` / `popUpMenu` registered but have **no default `IPDF_JSPLATFORM`
  embedder hook** → patched PDFium build or JS-level shim (Phase 6)
