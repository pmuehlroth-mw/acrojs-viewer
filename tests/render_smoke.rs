//! Headless integration test for issue #6 (spec: `docs/specs/spec-engine-bringup.md`).
//!
//! Exercises the crate's public `ffi` API exactly as a consumer would: open the
//! self-calculating sheet, assert a **7-page** count, and assert that rendering
//! page 1 (the first page, 0-indexed) yields a non-empty RGBA8 bitmap whose
//! buffer length matches `width * height * 4`.
//!
//! The sample PDF is gitignored and the vendored PDFium library is fetched by
//! `scripts/bootstrap.sh`, so either may be absent on CI or a fresh checkout.
//! When that happens the test **skips** (early-returns and passes) rather than
//! failing, mirroring the skip pattern in `src/ffi.rs`'s smoke test. Integration
//! tests run with the crate root as their working directory, so the default
//! relative paths resolve there.

use std::path::Path;

use acrojs_viewer::ffi::Document;

/// Default location of the (gitignored) sample sheet, relative to the crate root.
const SAMPLE_PDF: &str = "selfcalc_charactersheet.pdf";
/// Presence marker for the vendored PDFium library (populated by bootstrap.sh).
const VENDOR_LIB: &str = "vendor/pdfium/lib/libpdfium.so";
/// The sheet has exactly seven pages (spec Outcome: "renders all 7 pages").
const EXPECTED_PAGES: usize = 7;

#[test]
fn opens_sample_asserts_seven_pages_and_renders_page_one() {
    // Skip (pass) when prerequisites are absent so CI without them stays green.
    if !Path::new(VENDOR_LIB).exists() {
        eprintln!(
            "skipping render_smoke: vendored PDFium library not present (run scripts/bootstrap.sh)"
        );
        return;
    }
    if !Path::new(SAMPLE_PDF).exists() {
        eprintln!("skipping render_smoke: sample PDF '{SAMPLE_PDF}' not present (gitignored)");
        return;
    }

    let doc = match Document::open(SAMPLE_PDF) {
        Ok(doc) => doc,
        Err(err) => panic!("failed to open sample PDF: {err}"),
    };

    assert_eq!(
        doc.page_count(),
        EXPECTED_PAGES,
        "sample sheet must report {EXPECTED_PAGES} pages"
    );

    // Page 1 == the first page; render_page is 0-indexed.
    let image = match doc.render_page(0, 200) {
        Ok(image) => image,
        Err(err) => panic!("failed to render page 1: {err}"),
    };

    assert!(image.width > 0, "rendered page must have non-zero width");
    assert!(image.height > 0, "rendered page must have non-zero height");
    assert!(!image.is_empty(), "rendered RGBA buffer must be non-empty");
    assert_eq!(
        image.pixels.len(),
        (image.width * image.height * 4) as usize,
        "RGBA buffer length must equal width * height * 4"
    );
}
