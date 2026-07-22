// acrojs-viewer — native Linux viewer that executes the Acrobat form JavaScript
// of self-calculating PDFs (PDFium + V8). Phase 1 (see docs/roadmap.md) is a
// read-only render: this binary parses the PDF path from the CLI and launches
// the eframe window; all PDFium access lives behind the `ffi` module.

use acrojs_viewer::app;

/// Default PDF opened when no path is given on the command line.
const DEFAULT_PDF: &str = "./selfcalc_charactersheet.pdf";

fn main() -> eframe::Result<()> {
    // First positional argument is the PDF path; fall back to the default.
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_PDF.to_string());
    app::run(path)
}
