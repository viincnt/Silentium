//! Asset source for GPUI: the Lucide SVGs, embedded in the binary by the
//! `lucide-static-svg` crate, and the app icon from `packages/brand`.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Path the app icon is served at.
pub const APP_ICON: &str = "brand/icon.webp";

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON {
            return Ok(Some(Cow::Borrowed(
                &include_bytes!("../../../packages/brand/icon/icon.webp")[..],
            )));
        }
        Ok(lucide_static_svg::asset_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Ok(lucide_static_svg::Icon::all()
            .iter()
            .map(|icon| icon.asset_path())
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
mod tests;
