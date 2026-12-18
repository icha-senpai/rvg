use std::borrow::Cow;

use gpui::{AssetSource, Img, SharedString, Svg, img, prelude::*, svg};

pub struct PortalArt;

macro_rules! assets {
    ($($name:literal),+ $(,)?) => {
        impl AssetSource for PortalArt {
            fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
                Ok(match path {
                    $($name => Some(Cow::Borrowed(include_bytes!(concat!("../../portal-preview/static/art/", $name)))),)+
                    _ => None
                })
            }

            fn list(&self, prefix: &str) -> gpui::Result<Vec<SharedString>> {
                Ok([$($name),+].into_iter().filter(|name| name.starts_with(prefix)).map(SharedString::from).collect())
            }
        }
    };
}

assets! {
    "admin.webp", "archive.webp", "arrival-glow.png", "arrival.webp", "avatar.webp",
    "databank.webp", "inbox.webp", "members.webp", "merchandise.webp",
    "operation-joined.png", "operation-leader.jpg", "operations-background.jpg",
    "operations.webp", "personal-ship.png", "planet.webp", "squadrons.webp", "symbol.webp",
    "wing.webp", "wordmark.webp",
}

pub fn image(name: &'static str) -> Img {
    // An asset path (not a remote URI) resolves through PortalArt on both targets.
    img(name).object_fit(gpui::ObjectFit::Contain)
}

pub fn icon(name: &str) -> Svg {
    let symbols = include_str!("../../portal-preview/static/art/operation-icons.svg");
    let key = format!("<symbol id=\"{name}\" viewBox=\"0 0 24 24\">");
    let body = symbols
        .split_once(&key)
        .and_then(|(_, tail)| tail.split_once("</symbol"))
        .map_or(
            match name {
                "search" => r#"<circle cx="10" cy="10" r="6"/><path d="m15 15 6 6"/>"#,
                "plus" => r#"<path d="M12 4v16M4 12h16"/>"#,
                "check" => r#"<path stroke-width="3" d="m4 12 5 5L20 6"/>"#,
                _ => "",
            },
            |(paths, _)| paths,
        );
    // GPUI tints the rasterized SVG; use a solid stroke as the alpha mask.
    let svg_data = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        body.replace("currentColor", "white")
    );
    svg()
        .data(svg_data.as_bytes())
        .text_color(gpui::rgb(0x8dbcf7))
}
