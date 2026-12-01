//! Provisional FLX Bon window icon.

#[path = "../../../assets/flx_bon_logo.rs"]
mod artwork;

pub fn icon() -> egui::IconData {
    egui::IconData { rgba: artwork::pixels(), width: 64, height: 64 }
}
