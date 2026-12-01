//! The ArtCraft mark and wordmarks, drawn from the SVGs in `docs/brand/` exactly as shipped (AGENTS.md §1.2: the
//! logos are used unmodified). The pictures come from the framework's SVG source, which bounds the decode and draws
//! nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../docs/brand/artcraft-mark.svg");

/// The square ArtCraft mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("ArtCraft".to_string(), MARK).extent(size).show(ui);
}

// //// Neoffice — the product name our builds show (`NEOFFICE_PRODUCT_NAME`) and the swap of upstream's name in translated text
// live in `neoffice_brand.rs`, a file of ours, since upstream's `brand.rs` (0.22) holds its logos; re-exported here so that the
// callers keep `crate::brand::name()` and `crate::brand::rebrand()`.
pub use crate::neoffice_brand::{UPSTREAM, name, rebrand};
