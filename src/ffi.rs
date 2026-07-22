//! `ffi` — the single boundary that owns all PDFium access.
//!
//! Per `docs/architecture.md`, this is the only module allowed to touch PDFium
//! or `unsafe`; every other component consumes the safe API exposed here and
//! never sees a raw handle. Phase 1 (see
//! `docs/specs/spec-engine-bringup.md`) needs three capabilities, all built on
//! `pdfium-render`'s high-level, safe API (raw `PdfiumLibraryBindings` are
//! deferred to Phase 2):
//!
//! 1. load the vendored `libpdfium` (V8) from `vendor/`, with a clear error if
//!    it is absent;
//! 2. open a document from a path and report its page count;
//! 3. rasterize a page to an RGBA8 buffer.
//!
//! `pdfium-render`'s high-level API is safe Rust, so this module currently
//! contains no `unsafe`; the boundary exists so any future raw FFI stays here.
//! No path here panics — every fallible step flows through [`FfiError`].

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use pdfium_render::prelude::{Pdfium, PdfiumError};

/// Directory, relative to a crate/working root, holding the vendored library
/// downloaded by `scripts/bootstrap.sh`.
const VENDOR_LIB_DIR: &str = "vendor/pdfium/lib";

/// Errors surfaced across the `ffi` boundary. Never panics on the load / open /
/// render path — callers get a `Result` to render as a user-visible message.
#[derive(Debug)]
pub enum FfiError {
    /// The vendored `libpdfium` was not found. Carries the paths that were
    /// probed so the user knows where it was expected (run `bootstrap.sh`).
    LibraryNotFound { searched: Vec<PathBuf> },
    /// The one-time PDFium initialization lock was poisoned by a prior panic.
    InitLockPoisoned,
    /// The global PDFium binding was already initialized elsewhere (a second,
    /// conflicting attempt to bind the library).
    AlreadyInitialized,
    /// A render was requested with a zero target width, which has no valid
    /// output size.
    ZeroRenderWidth,
    /// An error reported by the underlying `pdfium-render` / PDFium engine.
    Pdfium(PdfiumError),
}

impl fmt::Display for FfiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FfiError::LibraryNotFound { searched } => {
                write!(
                    f,
                    "could not find the vendored PDFium library; run scripts/bootstrap.sh. Looked in: {}",
                    searched
                        .iter()
                        .map(|p| p.display().to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            FfiError::InitLockPoisoned => {
                write!(
                    f,
                    "PDFium initialization lock was poisoned by a prior panic"
                )
            }
            FfiError::AlreadyInitialized => {
                write!(f, "the global PDFium binding was already initialized")
            }
            FfiError::ZeroRenderWidth => {
                write!(f, "render target width must be greater than zero")
            }
            FfiError::Pdfium(err) => write!(f, "PDFium error: {err}"),
        }
    }
}

impl Error for FfiError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            FfiError::Pdfium(err) => Some(err),
            _ => None,
        }
    }
}

impl From<PdfiumError> for FfiError {
    fn from(err: PdfiumError) -> Self {
        FfiError::Pdfium(err)
    }
}

/// A rasterized page: RGBA8 pixels plus their dimensions. `pixels` is
/// `width * height * 4` bytes in row-major, top-to-bottom order.
#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl RgbaImage {
    /// `true` when the buffer holds no pixel data.
    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }
}

/// Process-wide PDFium instance. PDFium's binding is a global singleton (only
/// one may exist per process), so it is initialized once and shared. Documents
/// borrow from it for the lifetime of the process.
static PDFIUM: OnceLock<Pdfium> = OnceLock::new();
/// Serializes the one-time initialization so two threads cannot both attempt to
/// construct the singleton (which would otherwise race inside `pdfium-render`).
static INIT_LOCK: Mutex<()> = Mutex::new(());

/// Returns the shared PDFium instance, binding to the vendored library on first
/// use. Idempotent and thread-safe; returns a clear error if the library is
/// absent instead of panicking.
fn engine() -> Result<&'static Pdfium, FfiError> {
    if let Some(pdfium) = PDFIUM.get() {
        return Ok(pdfium);
    }

    let _guard = INIT_LOCK.lock().map_err(|_| FfiError::InitLockPoisoned)?;

    // Re-check under the lock: another thread may have initialized while we
    // waited to acquire it.
    if let Some(pdfium) = PDFIUM.get() {
        return Ok(pdfium);
    }

    let bindings = Pdfium::bind_to_library(library_path()?)?;
    let pdfium = Pdfium::new(bindings);
    PDFIUM
        .set(pdfium)
        .map_err(|_| FfiError::AlreadyInitialized)?;
    PDFIUM.get().ok_or(FfiError::AlreadyInitialized)
}

/// Resolves the vendored `libpdfium` path, trying the working directory first
/// and then the compile-time crate root (so tests run from either location).
fn library_path() -> Result<PathBuf, FfiError> {
    let mut searched = Vec::new();
    let candidate_dirs = [
        PathBuf::from(VENDOR_LIB_DIR),
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(VENDOR_LIB_DIR),
    ];

    for dir in candidate_dirs {
        let lib = Pdfium::pdfium_platform_library_name_at_path(&dir);
        if lib.exists() {
            return Ok(lib);
        }
        searched.push(lib);
    }

    Err(FfiError::LibraryNotFound { searched })
}

/// A loaded PDF document. Owns the underlying `pdfium-render` document and
/// exposes only safe operations. All PDFium handles stay inside this module.
pub struct Document {
    inner: pdfium_render::prelude::PdfDocument<'static>,
}

impl Document {
    /// Opens the document at `path`, loading the vendored PDFium library on
    /// first use. Returns [`FfiError`] (never panics) if the library is missing
    /// or the file cannot be read as a PDF.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, FfiError> {
        let pdfium = engine()?;
        let inner = pdfium.load_pdf_from_file(path.as_ref(), None)?;
        Ok(Self { inner })
    }

    /// Number of pages in the document.
    pub fn page_count(&self) -> usize {
        self.inner.pages().len() as usize
    }

    /// Renders page `index` (0-based) to an RGBA8 buffer at `target_width`
    /// pixels wide, choosing the height that preserves the page's aspect ratio.
    /// Returns an error for an out-of-range index, a zero width, or a render
    /// failure.
    pub fn render_page(&self, index: usize, target_width: u32) -> Result<RgbaImage, FfiError> {
        if target_width == 0 {
            return Err(FfiError::ZeroRenderWidth);
        }

        let page_index = index_to_pdfium(index)?;
        let page = self.inner.pages().get(page_index)?;

        let width_pts = page.width().value.max(1.0);
        let height_pts = page.height().value.max(1.0);
        let target_width = clamp_to_pixels(target_width);
        let target_height = ((target_width as f32) * height_pts / width_pts)
            .round()
            .max(1.0) as i32;

        let bitmap = page.render(target_width, target_height, None)?;

        Ok(RgbaImage {
            width: bitmap.width().max(0) as u32,
            height: bitmap.height().max(0) as u32,
            pixels: bitmap.as_rgba_bytes(),
        })
    }
}

/// Converts a 0-based `usize` page index to PDFium's signed index type,
/// erroring rather than wrapping if it exceeds the addressable range.
fn index_to_pdfium(index: usize) -> Result<i32, FfiError> {
    i32::try_from(index).map_err(|_| FfiError::Pdfium(PdfiumError::PageIndexOutOfBounds))
}

/// Clamps a requested pixel width into PDFium's `i32` render range.
fn clamp_to_pixels(width: u32) -> i32 {
    width.min(i32::MAX as u32) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_PDF: &str = "selfcalc_charactersheet.pdf";

    #[test]
    fn missing_library_error_names_searched_paths() {
        let err = FfiError::LibraryNotFound {
            searched: vec![PathBuf::from("vendor/pdfium/lib/libpdfium.so")],
        };
        let msg = err.to_string();
        assert!(msg.contains("bootstrap.sh"));
        assert!(msg.contains("libpdfium.so"));
    }

    /// Smoke exercise of the full load -> open -> render path. Skips gracefully
    /// when the vendored library or the (gitignored) sample PDF is absent, so
    /// `cargo test` stays green on a checkout without them. The formal 7-page
    /// assertion is issue #6.
    #[test]
    fn opens_and_renders_sample_when_present() {
        if library_path().is_err() || !Path::new(SAMPLE_PDF).exists() {
            eprintln!("skipping: vendored PDFium or sample PDF not present");
            return;
        }

        let doc = match Document::open(SAMPLE_PDF) {
            Ok(doc) => doc,
            Err(err) => panic!("failed to open sample PDF: {err}"),
        };
        assert!(doc.page_count() > 0, "expected a non-empty document");

        let image = match doc.render_page(0, 200) {
            Ok(image) => image,
            Err(err) => panic!("failed to render page 0: {err}"),
        };
        assert!(!image.is_empty(), "rendered buffer must be non-empty");
        assert_eq!(
            image.pixels.len(),
            (image.width * image.height * 4) as usize,
            "RGBA buffer length must match width * height * 4"
        );
    }
}
