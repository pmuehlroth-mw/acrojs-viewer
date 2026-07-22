// acrojs-viewer library crate.
//
// Houses the components described in `docs/architecture.md`. Phase 1 introduces
// the `ffi` module, the single boundary that owns all PDFium access; later
// phases add `viewer`, `input`, `jsplatform`, `shims`, and `persistence`.

pub mod app;
pub mod ffi;
pub mod viewer;
