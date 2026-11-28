//! The window's root: the launcher, drawn from its last frame (GPUI Fast retains views).
use crate::Launcher;
use gpui::{div, prelude::*, Context, Entity, IntoElement, Render, Window};

pub struct Shell {
    launcher: Entity<Launcher>,
    /// The toasts, a view of their own over the launcher (`toast::Layer`).
    toasts: Entity<crate::toast::Layer>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let launcher = cx.new(|cx| Launcher::new(window, cx));
        let toasts = cx.new(|_| crate::toast::Layer);
        let layer = toasts.downgrade();
        launcher.update(cx, |launcher, _| launcher.toast_layer = Some(layer));
        Self { launcher, toasts }
    }

    /// The launcher it draws: for the window's close request, and for tests that drive the
    /// window as it opens.
    pub(crate) fn launcher(&self) -> Entity<Launcher> {
        self.launcher.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            // Cached: the launcher is drawn again only when it is notified.
            .child(
                self.launcher
                    .clone()
                    .cached(gpui::StyleRefinement::default().size_full()),
            )
            // Over it, the toasts: their frames draw only themselves.
            .child(
                div().absolute().top_0().left_0().size_full().child(
                    self.toasts
                        .clone()
                        .cached(gpui::StyleRefinement::default().size_full()),
                ),
            )
    }
}
