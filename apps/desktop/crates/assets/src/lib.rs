//! Asset source for GPUI: the Lucide SVGs, embedded in the binary by the
//! `lucide-static-svg` crate, the Devicon logos of `devicons`, and the app
//! icon from `packages/brand`.

pub mod devicons;

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// Path the app icon is served at.
pub const APP_ICON: &str = "brand/icon.webp";

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == APP_ICON {
            return Ok(Some(Cow::Borrowed(
                &include_bytes!("../../../../../packages/brand/icon/icon.webp")[..],
            )));
        }
        if let Some(bytes) = devicons::load(path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        Ok(lucide_static_svg::asset_bytes(path).map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let devicons = devicons::DEVICONS
            .iter()
            .map(|(name, _)| format!("{}{name}.svg", devicons::PREFIX));
        Ok(lucide_static_svg::Icon::all()
            .iter()
            .map(|icon| icon.asset_path().to_owned())
            .chain(devicons)
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}

#[cfg(test)]
mod tests;
