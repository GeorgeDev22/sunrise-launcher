//! The banner's mountains in a theme's own colours: Sunrise has its painted banner, and every
//! other built-in theme gets the same ridges and pines, tinted from its skyline colours, over
//! its scene (the sky alone shows only stars in a banner's height).
use gpui::{div, prelude::*, rgb, svg, Div, Hsla};
use sunrise_launcher_theme::night::Night;

/// `from` moved `part` (0 to 1) of the way to `to`, channel by channel.
fn blend(from: u32, to: u32, part: f32) -> u32 {
    let channel = |shift: u32| {
        let a = ((from >> shift) & 0xff) as f32;
        let b = ((to >> shift) & 0xff) as f32;
        (a + (b - a) * part).round() as u32 & 0xff
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// One layer of the art: the SVG at `path` filled with `colour`, over the whole banner.
fn layer(path: &'static str, colour: u32, opacity: f32) -> impl IntoElement {
    svg()
        .path(path)
        .absolute()
        .inset_0()
        .text_color(Hsla::from(rgb(colour)).opacity(opacity))
}

/// The three ridges and the pines, from the far skyline's colour to the near one's.
pub(crate) fn tinted(night: &Night) -> Div {
    let (far, near) = (night.art.far, night.art.near);
    div()
        .absolute()
        .inset_0()
        .child(layer("banner-ridge-far.svg", far, 0.7))
        .child(layer("banner-ridge-mid.svg", blend(far, near, 0.4), 0.85))
        .child(layer("banner-ridge-near.svg", blend(far, near, 0.75), 1.))
        .child(layer("banner-trees.svg", near, 1.))
}
