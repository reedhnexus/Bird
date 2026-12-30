use freya::animation::*;
use freya::prelude::*;
use freya::router::RouterContext;

use crate::components::{Button, Icon, IconType, LobbyHeroChip};
use birdclient_common::parse_mc_version;
use birdclient_core::clusters::ClusterKind;

use crate::hooks::{
    settled_or_loading, use_active_cluster_id, use_clusters, use_dispatch, use_game_snapshot,
    use_launcher, use_version_metadata,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::utils::sort_clusters_for_home;
use crate::view::app::{folder_in_use, launch_button_state, launch_syncing};

#[derive(PartialEq)]
pub struct ActiveClusterPanel;

impl Component for ActiveClusterPanel {
    fn render(&self) -> impl IntoElement {
        let clusters_query = use_clusters();
        let mut active_id = use_active_cluster_id();
        let dispatch = use_dispatch();
        let game = use_game_snapshot();
        let launcher = use_launcher();

        let clusters = settled_or_loading(&clusters_query).unwrap_or_default();

        let sorted = sort_clusters_for_home(clusters);

        if active_id.read().is_none()
            && let Some(first) = sorted.first()
        {
            *active_id.write() = Some(first.id);
        }

        let active = active_id
            .read()
            .and_then(|id| sorted.iter().find(|c| c.id == id).cloned())
            .or_else(|| sorted.first().cloned());

        let dep = active.as_ref().map(|c| c.id);
        let intro = use_animation_with_dependencies(&dep, |conf, _| {
            conf.on_creation(OnCreation::Run);
            conf.on_change(OnChange::Rerun);
            AnimNum::new(0., 1.)
                .time(440)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let p = intro.get().value();
        let slide_x = (p - 1.0) * 48.0;

        let parsed = active
            .as_ref()
            .and_then(|c| parse_mc_version(&c.mc_version));
        let metadata = use_version_metadata(
            parsed.as_ref().map(|p| p.major),
            parsed.and_then(|p| p.key()),
            active.as_ref().map(|c| c.mc_loader),
        );

        let Some(cluster) = active else {
            return rect()
                .vertical()
                .width(Size::fill())
                .main_align(Alignment::Center)
                .child(
                    label()
                        .text(t("birdclient.components.active_cluster_panel.empty"))
                        .width(Size::fill())
                        .font_size(text_size(24.))
                        .color(Color::WHITE.with_a(222)),
                )
                .child(LobbyHeroChip);
        };

        let version = cluster.default_name();
        let (title, subtitle) = if cluster.user_created && cluster.kind != ClusterKind::BirdClient {
            (cluster.name.clone(), version)
        } else {
            let mut parts: Vec<String> = Vec::new();
            let title = if cluster.has_own_name() {
                parts.push(version);
                cluster.name.clone()
            } else {
                version
            };
            parts.extend(metadata.map(|m| m.name.clone()));
            (title, parts.join(" · "))
        };
        let cluster_id = cluster.id;
        let syncing = launch_syncing(&launcher, cluster.uses_bundles());
        let (shared_dir_taken, launch_tooltip) = folder_in_use(&game, &sorted, cluster_id);

        rect()
            .vertical()
            .width(Size::fill())
            .main_align(Alignment::Center)
            .cross_align(Alignment::Center)
            .offset_x(slide_x)
            .opacity(p)
            .child(
                label()
                    .text(title).text_align(TextAlign::Center)
                    .width(Size::fill())
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .font_size(text_size(36.))
                    .line_height(1.1)
                    .font_weight(FontWeight::BOLD)
                    .color(Color::WHITE),
            )
            .child(
                label()
                    .text(subtitle).text_align(TextAlign::Center)
                    .width(Size::fill())
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .font_size(text_size(16.))
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(Color::WHITE.with_a(222)),
            )
            .child(
                rect()
                    .horizontal()
                    .spacing(12.)
                    .cross_align(Alignment::Center)
                    .margin(Gaps::new(21., 0., 0., 0.))
                    .child(rect().width(Size::px(32.)).height(Size::px(1.)))
                    .child(launch_button(
                        cluster_id,
                        dispatch,
                        launch_button_state(&game, cluster_id, syncing, shared_dir_taken),
                        launch_tooltip,
                    ))
                    .child(cluster_settings_button(cluster_id)),
            )
            .child(LobbyHeroChip)
    }
}

fn launch_button(
    cluster_id: i64,
    dispatch: crate::Actions,
    state: (&'static str, bool),
    tooltip: Option<String>,
) -> impl IntoElement {
    let (label, enabled) = state;
    Button::new()
        .primary()
        .launch_green()
        .large()
        .font_size(text_size(16.))
        .font_weight(FontWeight::SEMI_BOLD)
        .enabled(enabled)
        .map(tooltip.filter(|_| !enabled), Button::tooltip)
        .padding(Gaps::new_symmetric(15., 58.))
        .on_press(move |_| {
            if enabled {
                dispatch.launch_cluster(cluster_id);
            }
        })
        .child(Icon::new(IconType::Play).size(20.))
        .text(if enabled { "LAUNCH" } else { label })
}

fn cluster_settings_button(cluster_id: i64) -> impl IntoElement {
    Button::new()
        .secondary()
        .icon()
        .foreground(colors::fg_primary())
        .tooltip(t("birdclient.components.active_cluster_panel.settings"))
        .on_press(move |_| {
            let _ = RouterContext::get().push(Route::ClusterOverview { cluster_id });
        })
        .child(Icon::new(IconType::Settings04).size(20.))
}
