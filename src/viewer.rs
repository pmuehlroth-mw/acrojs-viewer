//! `viewer` — rasterizes PDF pages via the `ffi` boundary and blits them into
//! egui as textures (see `docs/architecture.md`: `viewer` "rasterize PDF pages
//! via PDFium, blit bitmaps into egui, zoom/scroll").
//!
//! Phase 1 (see `docs/specs/spec-engine-bringup.md`) is a read-only render: no
//! form-fill environment and no JavaScript. The plain page-render path of `ffi`
//! is used; the form-aware `FPDF_FFLDraw` path arrives with Phase 2.
//!
//! Rendering is **on demand**: all page rectangles are laid out (cheap) so the
//! scroll extent is correct, but a page is only rasterized once it is actually
//! visible, and the resulting texture is cached so it is not re-rasterized every
//! frame. The cache is keyed by `(page index, render width)` so issue #5's
//! zoom can extend the key without a redesign.

use std::collections::HashMap;

use eframe::egui;

use crate::ffi::Document;

/// Fixed rasterization width, in pixels, for Phase 1. Fit-width and zoom are
/// issue #5; a single stable width keeps the cache key constant for now while
/// leaving room for a variable width later.
const RENDER_WIDTH: u32 = 1000;

/// Fallback page aspect ratio (height / width) used to lay out a page before it
/// has been rasterized (US Letter portrait). Replaced by the page's true ratio
/// the moment it is first rendered, so on-screen pages always show the real
/// aspect ratio.
const DEFAULT_ASPECT: f32 = 11.0 / 8.5;

/// Vertical gap between consecutive pages, in points.
const PAGE_GAP: f32 = 12.0;

/// Displays a loaded document as a vertical stack of on-demand-rasterized pages.
pub struct Viewer {
    document: Document,
    page_count: usize,
    /// Cached page textures keyed by `(page index, render width)`.
    textures: HashMap<(usize, u32), egui::TextureHandle>,
    /// True page aspect ratios (height / width), learned on first rasterization.
    aspects: HashMap<usize, f32>,
}

impl Viewer {
    /// Wraps an already-opened document.
    pub fn new(document: Document) -> Self {
        let page_count = document.page_count();
        Self {
            document,
            page_count,
            textures: HashMap::new(),
            aspects: HashMap::new(),
        }
    }

    /// Number of pages in the document.
    pub fn page_count(&self) -> usize {
        self.page_count
    }

    /// Renders the vertical, scrollable stack of pages into `ui`.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let width = (ui.available_width() - 2.0 * PAGE_GAP)
                    .min(RENDER_WIDTH as f32)
                    .max(1.0);
                for index in 0..self.page_count {
                    ui.add_space(PAGE_GAP);
                    ui.vertical_centered(|ui| self.show_page(ui, index, width));
                }
                ui.add_space(PAGE_GAP);
            });
    }

    /// Lays out page `index` at `width` and, only if it is visible, paints its
    /// (cached, on-demand) texture. A render failure is shown in place and never
    /// crashes the event loop.
    fn show_page(&mut self, ui: &mut egui::Ui, index: usize, width: f32) {
        let aspect = self.aspects.get(&index).copied().unwrap_or(DEFAULT_ASPECT);
        let size = egui::vec2(width, width * aspect);
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        match self.texture(ui.ctx(), index) {
            Ok(texture) => {
                let source = egui::load::SizedTexture::new(texture.id(), texture.size_vec2());
                egui::Image::new(source)
                    .maintain_aspect_ratio(true)
                    .paint_at(ui, rect);
            }
            Err(message) => {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("page {}: {message}", index + 1),
                    egui::FontId::proportional(14.0),
                    egui::Color32::RED,
                );
            }
        }
    }

    /// Returns the cached texture for `index`, rasterizing (once) on a miss.
    /// Learns the page's true aspect ratio on first render and requests a
    /// repaint so the corrected layout is shown promptly.
    fn texture(
        &mut self,
        ctx: &egui::Context,
        index: usize,
    ) -> Result<egui::TextureHandle, String> {
        let key = (index, RENDER_WIDTH);
        if let Some(texture) = self.textures.get(&key) {
            return Ok(texture.clone());
        }

        let image = self
            .document
            .render_page(index, RENDER_WIDTH)
            .map_err(|err| err.to_string())?;
        if image.width > 0 {
            self.aspects
                .insert(index, image.height as f32 / image.width as f32);
        }

        let color = egui::ColorImage::from_rgba_unmultiplied(
            [image.width as usize, image.height as usize],
            &image.pixels,
        );
        let texture =
            ctx.load_texture(format!("page-{index}"), color, egui::TextureOptions::LINEAR);
        self.textures.insert(key, texture.clone());
        ctx.request_repaint();
        Ok(texture)
    }
}
