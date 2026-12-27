use freya::prelude::*;
use freya::query::MutationStateData;
use freya::router::RouterContext;
use birdclient_auth::MinecraftAccount;

use crate::components::{Avatar, Button, Icon, IconType, OverlayPopup, TextInput, use_microsoft_login};
use crate::hooks::{AddOfflineAccountKeys, try_default_account, use_add_offline_account, use_current_account};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();
        let add_offline = use_add_offline_account();
        let offline_username = use_state(String::new);
        let mut show_offline = use_state(|| false);
        let offline_error = match &*add_offline.read().state() {
            MutationStateData::Settled { res: Err(err), .. } => Some(err.to_string()),
            MutationStateData::Loading { res: Some(Err(err)) } => Some(err.to_string()),
            _ => None,
        };
        let offline_added = matches!(
            &*add_offline.read().state(),
            MutationStateData::Settled { res: Ok(_), .. }
        );
        use_side_effect(move || {
            if offline_added {
                let _ = RouterContext::get().replace(Route::OnboardingBundlePicker {});
            }
        });
        let account = try_default_account(&account_query);
        let has_account = account.is_some();

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("birdclient.onboarding.account.title"),
                t("birdclient.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => account_preview(account).into_element(),
                None => {
                    let start = msa.clone();
                    sign_in_card(
                        msa.pending,
                        msa.error.clone(),
                        move |_| start.start(),
                        move |_| show_offline.set(true),
                    )
                    .into_element()
                }
            })
            .into_element();

        let page = onboarding_page(
            onboarding_illustration(IconType::OnboardingAccount),
            content,
            onboarding_nav(
                Some(Route::OnboardingLanguage {}),
                Route::OnboardingBundlePicker {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
            .maybe_child(show_offline.read().then(|| offline_account_dialog(
                offline_username,
                offline_error,
                add_offline.clone(),
                show_offline,
            )))
            .maybe_child(msa.popup())
    }
}

fn account_preview(account: &MinecraftAccount) -> impl IntoElement {
    rect()
        .horizontal()
        .width(Size::fill())
        .spacing(24.)
        .child(
            rect()
                .horizontal()
                .spacing(12.)
                .cross_align(Alignment::Center)
                .child(
                    Avatar::new(account.id.to_string())
                        .width(Size::px(48.))
                        .height(Size::px(48.)),
                )
                .child(
                    rect()
                        .vertical()
                        .spacing(4.)
                        .child(
                            label()
                                .text(account.username.clone())
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(account.id.to_string())
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        ),
                ),
        )
        .into_element()
}

fn sign_in_card(
    pending: bool,
    error: Option<String>,
    on_add: impl FnMut(Event<PressEventData>) + 'static,
    on_offline: impl FnMut(Event<PressEventData>) + 'static,
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            rect()
                .horizontal()
                .spacing(8.)
                .child(
                    Button::new()
                        .primary()
                        .large()
                        .enabled(!pending)
                        .on_press(on_add)
                        .child(Icon::new(IconType::Globe01).size(16.))
                        .text(if pending {
                            t("birdclient.onboarding.account.signing_in")
                        } else {
                            t("birdclient.onboarding.account.add")
                        }),
                )
                .child(
                    Button::new()
                        .secondary()
                        .large()
                        .on_press(on_offline)
                        .child(Icon::new(IconType::Users01).size(16.))
                        .text(t("birdclient.onboarding.account.offline")),
                ),
        )
        .maybe_child(error.map(|message| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(6.)
                .child(
                    Icon::new(IconType::AlertTriangle)
                        .size(13.)
                        .color(colors::danger()),
                )
                .child(
                    label()
                        .text(message)
                        .font_size(text_size(12.))
                        .color(colors::danger()),
                )
                .into_element()
        }))
        .into_element()
}


fn offline_account_dialog(
    username: State<String>,
    error: Option<String>,
    add_offline: freya::query::UseMutation<crate::hooks::AddOfflineAccountMutation>,
    mut show: State<bool>,
) -> impl IntoElement {
    OverlayPopup::new()
        .on_close(move |()| show.set(false))
        .child(
            rect()
                .width(Size::window_percent(100.))
                .height(Size::window_percent(100.))
                .center()
                .child(
                    rect()
                        .vertical()
                        .width(Size::px(360.))
                        .max_width(Size::window_percent(90.))
                        .spacing(14.)
                        .padding(Gaps::new_all(20.))
                        .corner_radius(rounded(14.))
                        .background(colors::page_elevated())
                        .child(
                            label()
                                .text(t("birdclient.settings.accounts.offline.title"))
                                .font_size(text_size(18.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(TextInput::new(username).placeholder(t(
                            "birdclient.settings.accounts.offline.username_placeholder",
                        )))
                        .maybe_child(error.map(|message| {
                            label()
                                .text(message)
                                .font_size(text_size(12.))
                                .color(colors::danger())
                                .into_element()
                        }))
                        .child(
                            rect()
                                .horizontal()
                                .main_align(Alignment::End)
                                .spacing(8.)
                                .child(
                                    Button::new()
                                        .ghost()
                                        .on_press(move |_| show.set(false))
                                        .text(t("birdclient.common.cancel")),
                                )
                                .child(
                                    Button::new()
                                        .primary()
                                        .on_press(move |_| {
                                            let name = username.peek().trim().to_string();
                                            if !name.is_empty() {
                                                add_offline.mutate(AddOfflineAccountKeys { username: name });
                                            }
                                        })
                                        .child(Icon::new(IconType::Plus).size(16.))
                                        .text(t("birdclient.settings.accounts.offline.confirm")),
                                ),
                        ),
                ),
        )
        .into_element()
}
