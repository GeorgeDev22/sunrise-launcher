//! Share log: an upload to mclo.gs that happens only after the player confirms, without their
//! home folder or names (`game_log`), and the links it leaves. Every link is kept with its delete
//! token in `shared-logs.json` (`game_log::store`), so it can be copied, opened or deleted again
//! after a failed delete, a profile switch or a restart; an entry goes only once its paste is gone.
use super::tail::plain_error;
use super::*;
use crate::widgets::feedback::banner_dismiss;
use sunrise_launcher::game_log::store;

/// A shared log in the list: its entry, whether a delete is running and why the last one failed.
pub(super) struct SharedRow {
    pub(super) entry: store::Entry,
    busy: bool,
    error: Option<String>,
}

impl SharedRow {
    /// The shared logs the store still holds, forgetting those older than it keeps them.
    pub(super) fn load() -> Vec<SharedRow> {
        store::load_pruned(&store::path(), store::now())
            .into_iter()
            .map(|entry| SharedRow {
                entry,
                busy: false,
                error: None,
            })
            .collect()
    }

    /// "Survival · 2026-11-28", the profile and day it was shared.
    fn details(&self) -> String {
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(self.entry.at);
        let day = chrono::DateTime::<chrono::Local>::from(at).format("%Y-%m-%d");
        match self.entry.profile.is_empty() {
            true => day.to_string(),
            false => format!("{} · {day}", self.entry.profile),
        }
    }
}

impl Launcher {
    /// Uploads this run's lines, or the profile's `latest.log` when this session has none.
    pub(super) fn share_log(
        &mut self,
        home: std::path::PathBuf,
        profile: String,
        cx: &mut Context<Self>,
    ) {
        let source = match self.log_is_run(&home) {
            true => Ok(self
                .prepare_log
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join("\n")
                + "\n"),
            false => Err(self
                .ui
                .home
                .tabs
                .logs
                .target(&home)
                .unwrap_or_else(|| home.join("logs/latest.log"))),
        };
        let log = match &source {
            Ok(_) => String::new(),
            Err(path) => path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        };
        let logs = &mut self.ui.home.tabs.logs;
        logs.confirm = false;
        logs.sharing = true;
        logs.share_error = None;
        let task = cx.background_executor().spawn(async move {
            let text = match source {
                Ok(text) => text,
                Err(path) => match std::fs::read(&path) {
                    Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                    Err(e) => {
                        return Err(trf(
                            "Could not read the log: {error}",
                            &[("error", &plain_error(&e))],
                        )
                        .to_string())
                    }
                },
            };
            let game = sunrise_launcher::backend::game_home();
            let homes = [home.as_path(), game.as_path()];
            let names = game_log::names(&homes);
            let shared = game_log::share(
                &game_log::api(),
                &game_log::private(&text, dirs::home_dir().as_deref(), &names),
            )?;
            // The link is out there now: keep its token before anything else can go wrong.
            let entry = store::Entry::new(&shared, store::now(), &profile, &log);
            let _ = store::record(&store::path(), entry.clone());
            Ok(entry)
        });
        self.finish_share(task, cx);
    }

    /// Deletes the shared log `id`; it leaves the list and the store only when that worked.
    fn unshare_log(&mut self, id: &str, cx: &mut Context<Self>) {
        let logs = &mut self.ui.home.tabs.logs;
        let Some(row) = logs.shared.iter_mut().find(|r| r.entry.id == id) else {
            return;
        };
        if row.busy {
            return;
        }
        row.busy = true;
        row.error = None;
        let shared = row.entry.shared();
        let task = cx.background_executor().spawn(async move {
            let done = game_log::unshare(&game_log::api(), &shared);
            // A store that can't be written leaves the entry for the next start to retry.
            let _ = store::forget_if_deleted(&store::path(), &shared.id, &done);
            (shared.id, done)
        });
        cx.spawn(async move |this, cx| {
            let (id, done) = task.await;
            let _ = this.update(cx, |this, cx| {
                let rows = &mut this.ui.home.tabs.logs.shared;
                match done {
                    Ok(()) => rows.retain(|r| r.entry.id != id),
                    Err(e) => {
                        if let Some(row) = rows.iter_mut().find(|r| r.entry.id == id) {
                            row.busy = false;
                            row.error = Some(e);
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn finish_share(
        &mut self,
        task: gpui::Task<Result<store::Entry, String>>,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            let done = task.await;
            let _ = this.update(cx, |this, cx| {
                let logs = &mut this.ui.home.tabs.logs;
                logs.sharing = false;
                match done {
                    Ok(entry) => {
                        logs.shared.push(SharedRow {
                            entry,
                            busy: false,
                            error: None,
                        });
                        logs.show_shared = true;
                    }
                    Err(e) => logs.share_error = Some(e),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// What stands between the toolbar and the log while sharing: the question before an upload
    /// (what is removed, where it goes), then the link it left or why it failed.
    pub(super) fn share_panel(
        &self,
        home: &std::path::Path,
        profile: &str,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let logs = &self.ui.home.tabs.logs;
        let column = || div().flex_none().flex().flex_col().gap(px(8.));
        if logs.confirm {
            let (home, profile) = (home.to_path_buf(), profile.to_string());
            return Some(
                column()
                    .child(banner(
                        Tone::Info,
                        tr("Upload this log to mclo.gs?"),
                        Some(
                            tr("mclo.gs is a paste service for Minecraft logs. Anyone with the link can read the log until it is deleted or unread for 90 days. Your home folder, user name and account names are taken out first.")
                                .into(),
                        ),
                    ))
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(secondary("home-logs-share-no", tr("Cancel")).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.ui.home.tabs.logs.confirm = false;
                                    cx.notify();
                                }),
                            ))
                            .child(primary("home-logs-share-yes", tr("Upload")).on_click(
                                cx.listener(move |this, _, _, cx| {
                                    this.share_log(home.clone(), profile.clone(), cx);
                                    cx.notify();
                                }),
                            )),
                    ),
            );
        }
        let list = (logs.show_shared && !logs.shared.is_empty()).then(|| self.shared_list(cx));
        let sending = logs.sharing.then(|| muted(tr("Sending…")));
        let error = logs
            .share_error
            .as_ref()
            .map(|e| banner(Tone::Danger, e.clone(), None));
        match (sending, error, list) {
            (None, None, None) => None,
            (sending, error, list) => {
                Some(column().children(sending).children(error).children(list))
            }
        }
    }

    /// The "Shared logs" list: every link still alive, newest first, each with Copy link, Open and
    /// Delete it, or Retry and the reason when the last delete failed.
    fn shared_list(&self, cx: &mut Context<Self>) -> Div {
        let rows = self.ui.home.tabs.logs.shared.iter().rev().enumerate();
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(muted(tr("Shared logs")))
                    .child(
                        banner_dismiss("home-logs-shared-hide").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.ui.home.tabs.logs.show_shared = false;
                                cx.notify();
                            },
                        )),
                    ),
            )
            .children(rows.map(|(n, row)| self.shared_row(n, row, cx)))
    }

    /// One shared log: its address and where it came from, then what can be done with it.
    fn shared_row(&self, n: usize, row: &SharedRow, cx: &mut Context<Self>) -> Div {
        let id = |name: &'static str| ElementId::from((SharedString::from(name), n));
        let (url, open, copy, gone) = (
            row.entry.url.clone(),
            row.entry.url.clone(),
            row.entry.url.clone(),
            row.entry.id.clone(),
        );
        let delete = match (row.busy, row.error.is_some()) {
            (true, _) => tr("Deleting…"),
            (false, true) => tr("Retry"),
            (false, false) => tr("Delete it"),
        };
        let mut remove = secondary(id("home-logs-unshare"), delete);
        if !row.busy {
            remove = remove.on_click(cx.listener(move |this, _, _, cx| {
                this.unshare_log(&gone, cx);
                cx.notify();
            }));
        }
        let line = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(div().truncate().child(url))
                    .child(muted(row.details())),
            )
            .child(
                secondary(id("home-logs-link-copy"), tr("Copy link")).on_click(move |_, _, cx| {
                    crate::selectable::clipboard::copy_to_clipboard(
                        cx,
                        gpui::ClipboardItem::new_string(copy.clone()),
                    )
                }),
            )
            .child(
                secondary(id("home-logs-link-open"), tr("Open"))
                    .on_click(move |_, _, cx| cx.open_url(&open)),
            )
            .child(remove);
        div().flex().flex_col().gap(px(4.)).child(line).children(
            row.error
                .as_ref()
                .map(|e| banner(Tone::Danger, e.clone(), None)),
        )
    }
}
