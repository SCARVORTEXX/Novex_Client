use freya::prelude::*;
use freya::query::MutationStateData;
use oneclient_auth::MinecraftAccount;
use std::path::PathBuf;

use crate::components::{Avatar, Button, Icon, IconType, Segment, SegmentedControl, TextInput, use_microsoft_login};
use crate::hooks::{
    AddOfflineAccountKeys, invalidate_local_skin_query, try_default_account, use_add_offline_account, use_current_account,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::view::onboarding::{
    onboarding_illustration, onboarding_nav, onboarding_page, step_heading,
};

#[derive(PartialEq)]
pub struct OnboardingAccount;

impl Component for OnboardingAccount {
    fn render(&self) -> impl IntoElement {
        let account_query = use_current_account();
        let msa = use_microsoft_login();
        let offline = use_add_offline_account();
        let offline_pending = offline.read().state().is_loading();
        let offline_error = match &*offline.read().state() {
            MutationStateData::Settled { res: Err(err), .. }
            | MutationStateData::Loading {
                res: Some(Err(err)),
            } => Some(err.to_string()),
            _ => None,
        };
        let offline_username = use_state(|| String::new());

        let account = try_default_account(&account_query);
        let has_account = account.is_some();

        let content = rect()
            .vertical()
            .width(Size::fill())
            .spacing(24.)
            .child(step_heading(
                t("oneclient.onboarding.account.title"),
                t("oneclient.onboarding.account.subtitle"),
            ))
            .child(match &account {
                Some(account) => rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(18.)
                    .child(account_preview(account))
                    .maybe_child(account.is_offline().then(|| OfflineSkinSetup { account: account.id }.into_element()))
                    .into_element(),
                None => {
                    let start = msa.clone();
                    let offline_add = offline.clone();
                    let offline_name = offline_username.clone();
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .spacing(14.)
                        .child(
                            label()
                                .text("Use an offline account")
                                .font_size(text_size(16.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            TextInput::new(offline_username)
                                .placeholder("Offline Minecraft username"),
                        )
                        .child(
                            Button::new()
                                .primary()
                                .large()
                                .enabled(!offline_pending && !offline_name.peek().trim().is_empty())
                                .on_press(move |_| {
                                    let username = offline_name.peek().trim().to_string();
                                    if !username.is_empty() {
                                        offline_add.mutate(AddOfflineAccountKeys { username });
                                    }
                                })
                                .text(if offline_pending {
                                    "Creating offline profile"
                                } else {
                                    "Continue Offline"
                                }),
                        )
                        .child(
                            label()
                                .text("Or sign in with Microsoft")
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
                        )
                        .child(
                            sign_in_card(msa.pending, msa.error.clone(), move |_| start.start()),
                        )
                        .maybe_child(offline_error.map(|message| {
                            label()
                                .text(message)
                                .font_size(text_size(12.))
                                .color(colors::danger())
                                .into_element()
                        }))
                        .child(
                            label()
                                .text("Choose an offline username. You can connect a Microsoft account later.")
                                .font_size(text_size(12.))
                                .color(colors::fg_secondary()),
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
                Route::OnboardingBundles {},
                has_account,
            ),
        );

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(page)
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
) -> impl IntoElement {
    rect()
        .vertical()
        .spacing(12.)
        .cross_align(Alignment::Start)
        .child(
            Button::new()
                .primary()
                .large()
                .enabled(!pending)
                .on_press(on_add)
                .child(Icon::new(IconType::Globe01).size(16.))
                .text(if pending {
                    t("oneclient.onboarding.account.signing_in")
                } else {
                    t("oneclient.onboarding.account.add")
                }),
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


#[derive(PartialEq)]
struct OfflineSkinSetup {
    account: uuid::Uuid,
}

impl Component for OfflineSkinSetup {
    fn render(&self) -> impl IntoElement {
        let account = self.account;
        let mut file = use_state(|| None::<PathBuf>);
        let name = use_state(|| "My skin".to_string());
        let slim = use_state(|| false);
        let mut status = use_state(|| None::<String>);

        let selected = file
            .read()
            .as_ref()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "No skin selected".into());

        let mut choose_file = file;
        let choose = Button::new()
            .secondary()
            .on_press(move |_| {
                let mut choose_file = choose_file;
                spawn(async move {
                    if let Some(handle) = rfd::AsyncFileDialog::new()
                        .set_title("Choose your offline Minecraft skin")
                        .add_filter("PNG skin", &["png"])
                        .pick_file()
                        .await
                    {
                        choose_file.set(Some(handle.path().to_path_buf()));
                    }
                });
            })
            .child(Icon::new(IconType::Folder).size(14.))
            .text("Choose skin PNG");

        let import_path = file.read().clone();
        let import_name = name.read().trim().to_string();
        let variant = if *slim.read() {
            oneclient_mc::SkinVariant::Slim
        } else {
            oneclient_mc::SkinVariant::Classic
        };
        let mut import_status = status;
        let import = Button::new()
            .primary()
            .enabled(import_path.is_some() && !import_name.is_empty())
            .on_press(move |_| {
                let Some(path) = import_path.clone() else { return; };
                let mut status = import_status;
                let name = import_name.clone();
                let variant = variant.clone();
                spawn(async move {
                    match oneclient_mc::save_local_skin(account, &path, &name, variant).await {
                        Ok(_) => {
                            status.set(Some("Skin saved to your offline account.".into()));
                            invalidate_local_skin_query().await;
                        }
                        Err(err) => status.set(Some(err.to_string())),
                    }
                });
            })
            .text("Import skin");

        rect()
            .vertical()
            .width(Size::fill())
            .spacing(10.)
            .child(
                label()
                    .text("Add an offline skin (optional)")
                    .font_size(text_size(15.))
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(colors::fg_primary()),
            )
            .child(
                label()
                    .text("Choose a PNG skin now, or skip and add one later from Novex Wardrobe.")
                    .font_size(text_size(12.))
                    .color(colors::fg_secondary()),
            )
            .child(TextInput::new(name).placeholder("Skin name").compact().width(Size::fill()))
            .child(
                SegmentedControl::new(slim)
                    .segment(Segment::new(false).label("Classic"))
                    .segment(Segment::new(true).label("Slim")),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .cross_align(Alignment::Center)
                    .spacing(10.)
                    .child(choose)
                    .child(label().text(selected).width(Size::flex(1.0)).font_size(text_size(12.)).color(colors::fg_secondary())),
            )
            .child(import)
            .maybe_child(status.read().clone().map(|message| {
                label()
                    .text(message)
                    .font_size(text_size(12.))
                    .color(colors::fg_secondary())
                    .into_element()
            }))
    }
}
