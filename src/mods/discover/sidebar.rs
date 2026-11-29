//! Discover's filter column: every category with how many mods it holds, and the switch that
//! keeps to the mods that fit the profile's build. Below `WIDE` of content it gives way to the
//! category dropdown and the Show all switch in the filter row.
use super::*;

/// The content width from which the column shows.
const WIDE: f32 = 720.;
/// The column's width, and the room it takes from the grid with its gap.
const COLUMN: f32 = 196.;
const GAP: f32 = 20.;

impl Launcher {
    pub(in crate::mods) fn discover_sidebar_shown(&self) -> bool {
        self.content_width() >= WIDE
    }

    /// How wide the grid of mods is: the content, less the filter column when it shows.
    pub(in crate::mods) fn discover_list_width(&self) -> f32 {
        let width = self.content_width();
        if self.discover_sidebar_shown() {
            width - COLUMN - GAP
        } else {
            width
        }
    }

    /// The column: All mods, the categories that hold a mod (the picked one always), most first,
    /// then the fit switch.
    pub(in crate::mods) fn discover_sidebar(
        &self,
        all: usize,
        mut counts: Vec<(String, usize)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let f = &self.mods_state.filters;
        counts.retain(|(k, n)| *n > 0 || f.category.as_ref() == Some(k));
        counts.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
        let mut column = div()
            .flex_none()
            .w(px(COLUMN))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(category_row(
                ("discover-category-all", 0),
                tr("All mods").to_owned(),
                all,
                f.category.is_none(),
                None,
                cx,
            ))
            .child(heading(tr("Categories")));
        for (n, (key, count)) in counts.into_iter().enumerate() {
            let on = f.category.as_ref() == Some(&key);
            column = column.child(category_row(
                ("discover-category", n),
                category_label(&key),
                count,
                on,
                Some(key),
                cx,
            ));
        }
        column.child(heading(tr("Show"))).child(self.fit_switch(cx))
    }

    /// "Only mods that fit": on keeps the list to the build's mods; off is Show all.
    fn fit_switch(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let only_fitting = !self.mods_state.filters.show_all;
        div()
            .id("discover-fit-only")
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .cursor_pointer()
            .text_size(px(tokens::LABEL))
            .text_color(c(palette().muted))
            .child(div().min_w_0().child(tr("Only mods that fit")))
            .child(switch("discover-fit-only-switch", only_fitting).tab_stop(false))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.mods_state.filters.show_all = !this.mods_state.filters.show_all;
                this.mods_state.limit = 0;
                cx.notify();
            }))
    }
}

fn heading(label: &str) -> Div {
    div()
        .px(px(10.))
        .pt(px(14.))
        .pb(px(4.))
        .text_size(px(tokens::SMALL))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(palette().muted))
        .child(label.to_owned())
}

/// One row of the column: its name and count, filled when it is the pick. A click picks `key`
/// (None: every category).
fn category_row(
    id: (&'static str, usize),
    label: String,
    count: usize,
    on: bool,
    key: Option<String>,
    cx: &mut Context<Launcher>,
) -> Stateful<Div> {
    let p = palette();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .px(px(10.))
        .py(px(6.))
        .rounded(tokens::r(tokens::R_CONTROL))
        .cursor_pointer()
        .text_size(px(tokens::LABEL))
        .text_color(c(if on { p.text } else { p.muted }))
        .when(on, |d| d.bg(c(p.selected)))
        .when(!on, |d| d.hover(|s| s.bg(c(p.hover)).text_color(c(p.text))))
        .tab_index(0)
        .focus_visible(|s| s.border_1().border_color(c(p.focus)))
        .child(div().min_w_0().truncate().child(label))
        .child(
            div()
                .flex_none()
                .text_size(px(tokens::SMALL))
                .child(count.to_string()),
        )
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.mods_state.filters.category = key.clone();
            this.mods_state.limit = 0;
            cx.notify();
        }))
}
