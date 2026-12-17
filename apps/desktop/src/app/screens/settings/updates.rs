//! The Updates section of the About page: look for a newer release, and
//! download and install it. The work itself is in the `updater` crate; this
//! keeps what the page shows while it goes on.

use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};

use gpui::{AnyElement, Context, FontWeight, div, prelude::*, rgb};
use lucide_static_svg::Icon;
use updater::Release;

use super::form::{button_with, handler, section, setting_inline};
use crate::app::{Silentium, VERSION};
use i18n::{Msg, t};
use theme::ui;

#[derive(Clone, Default)]
pub(crate) enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    /// Fetching the file, then putting it in place.
    Installing(Release),
    Failed(String),
}

#[derive(Default)]
pub(crate) struct UpdateUi {
    pub(crate) state: UpdateState,
    /// Bytes of the download received so far.
    received: Arc<AtomicU64>,
}

/// How much of `total` is `received`, as a whole percent.
fn percent(received: u64, total: u64) -> u64 {
    (received * 100).checked_div(total).unwrap_or(0).min(100)
}

impl Silentium {
    /// Asks GitHub for the latest release. A check the user did not ask for
    /// says nothing when there is nothing new, or when it fails.
    pub(crate) fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update.state,
            UpdateState::Checking | UpdateState::Installing(_)
        ) {
            return;
        }
        if manual {
            self.update.state = UpdateState::Checking;
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async { updater::check(VERSION) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.update.state = match found {
                    Ok(Some(release)) => UpdateState::Available(release),
                    Ok(None) if manual => UpdateState::UpToDate,
                    Err(e) if manual => UpdateState::Failed(e.to_string()),
                    _ => UpdateState::Idle,
                };
                cx.notify();
            });
        })
        .detach();
    }

    /// Downloads the release on offer, replaces the app with it and quits;
    /// the new one is already starting.
    fn install_update(&mut self, cx: &mut Context<Self>) {
        let UpdateState::Available(release) = self.update.state.clone() else {
            return;
        };
        self.update.state = UpdateState::Installing(release.clone());
        let received = self.update.received.clone();
        received.store(0, Ordering::Relaxed);
        cx.notify();

        let work = cx.background_executor().spawn(async move {
            let archive =
                updater::download::fetch(&release, &updater::install::download_dir(), &received)?;
            updater::install::install(&archive)
        });
        cx.spawn(async move |this, cx| {
            // Redraw while the download goes on, so the percent moves.
            let ticker = cx.spawn({
                let this = this.clone();
                async move |cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(250))
                            .await;
                        if this.update(cx, |_, cx| cx.notify()).is_err() {
                            break;
                        }
                    }
                }
            });
            let result = work.await;
            drop(ticker);
            let _ = this.update(cx, |this, cx| match result {
                Ok(()) => cx.quit(),
                Err(e) => {
                    this.update.state = UpdateState::Failed(e.to_string());
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn updates_section(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let colors = ui();
        let state = self.update.state.clone();
        let status = |text: String| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_sm().font_weight(FontWeight::MEDIUM).child(text))
        };
        let check = |label: &'static str, cx: &mut Context<Self>| {
            button_with(
                "update-check",
                Some(Icon::RefreshCw),
                label,
                handler(|this, _, cx| this.check_for_updates(true, cx)),
                cx,
            )
        };
        let (left, right): (AnyElement, Option<AnyElement>) = match &state {
            UpdateState::Idle => (
                status(format!("Silentium {VERSION}")).into_any_element(),
                Some(check(t(Msg::CheckForUpdates), cx)),
            ),
            UpdateState::Checking => (
                status(t(Msg::UpdateChecking).to_owned()).into_any_element(),
                None,
            ),
            UpdateState::UpToDate => (
                status(t(Msg::UpdateUpToDate).to_owned()).into_any_element(),
                Some(check(t(Msg::CheckForUpdates), cx)),
            ),
            UpdateState::Available(release) => (
                status(format!(
                    "Silentium {} {}",
                    release.version,
                    t(Msg::UpdateAvailable)
                ))
                .into_any_element(),
                Some(button_with(
                    "update-install",
                    Some(Icon::Download),
                    t(Msg::UpdateInstall),
                    handler(|this, _, cx| this.install_update(cx)),
                    cx,
                )),
            ),
            UpdateState::Installing(release) => {
                let got = self.update.received.load(Ordering::Relaxed);
                let text = if got >= release.asset.size && release.asset.size > 0 {
                    t(Msg::UpdateInstalling).to_owned()
                } else {
                    format!(
                        "{} {} \u{2026} {}%",
                        t(Msg::UpdateDownloading),
                        release.version,
                        percent(got, release.asset.size)
                    )
                };
                (status(text).into_any_element(), None)
            }
            UpdateState::Failed(why) => (
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .child(t(Msg::UpdateFailed)),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(colors.muted))
                            .child(why.clone()),
                    )
                    .into_any_element(),
                Some(check(t(Msg::CheckForUpdates), cx)),
            ),
        };
        let main = div()
            .px_4()
            .py_3()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .child(left)
            .children(right)
            .into_any_element();

        let mut rows = vec![main];
        if let UpdateState::Available(release) | UpdateState::Installing(release) = &state {
            let notes: String = release
                .notes
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .take(8)
                .collect::<Vec<_>>()
                .join("\n");
            if !notes.is_empty() {
                rows.push(
                    div()
                        .px_4()
                        .py_3()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .child(t(Msg::UpdateNotes)),
                        )
                        .child(div().text_xs().text_color(rgb(colors.muted)).child(notes))
                        .into_any_element(),
                );
            }
        }
        rows.push(setting_inline(
            t(Msg::CheckAutomatically),
            t(Msg::CheckAutomaticallyBlurb),
            ui::switch(
                "update-auto",
                self.settings.updates.check,
                handler(|this, _, cx| {
                    this.settings.updates.check = !this.settings.updates.check;
                    this.settings.save();
                    cx.notify();
                }),
                cx,
            ),
        ));
        section(t(Msg::Updates), rows)
    }
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn the_percent_of_a_download_stays_between_0_and_100() {
        assert_eq!(percent(0, 0), 0);
        assert_eq!(percent(50, 200), 25);
        assert_eq!(percent(300, 200), 100);
    }
}
