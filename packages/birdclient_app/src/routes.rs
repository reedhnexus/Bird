use freya::prelude::*;
use freya::router::*;

use crate::i18n::t;
use crate::layout::AppShell;
use crate::layout::ClusterShell;
use crate::layout::OnboardingShell;
use crate::layout::RootLayout;
use crate::layout::SettingsShell;

use crate::view::{
    NotFound, Relocating, Startup,
    app::{
        Clusters, Debug, Home, Stats, Wardrobe,
        browser::{Browser, BrowserPackage},
        cluster::{
            ClusterDataPacks, ClusterLitematica, ClusterLogs, ClusterMods, ClusterOverview,
            ClusterScreenshots,
            ClusterSettings, ClusterShaders, ClusterTextures, ClusterWorlds, ProcessLogs,
        },
        settings::{
            SettingsAccounts, SettingsApis, SettingsAppearance, SettingsChangelog,
            SettingsDeveloper, SettingsJava, SettingsLanguage, SettingsLauncher, SettingsMinecraft,
            SettingsStorage, SettingsThemeEditor,
        },
    },
    onboarding::{
        OnboardingAccount, OnboardingBundlePicker, OnboardingBundles, OnboardingLanguage, OnboardingLocation,
        OnboardingMigration, OnboardingPreferences, OnboardingSummary, OnboardingTerms,
        OnboardingWelcome,
    },
};

#[allow(unreachable_code)]
#[derive(Routable, Debug, Clone, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(RootLayout)]
        #[route("/")]
        Startup {},
        #[route("/moving")]
        Relocating {},

        #[layout(OnboardingShell)]
            #[route("/onboarding")]
            OnboardingWelcome {},
            #[route("/onboarding/location")]
            OnboardingLocation {},
            #[route("/onboarding/terms")]
            OnboardingTerms {},
            #[route("/onboarding/migration")]
            OnboardingMigration {},
            #[route("/onboarding/language")]
            OnboardingLanguage {},
            #[route("/onboarding/account")]
            OnboardingAccount {},
            #[route("/onboarding/preferences")]
            OnboardingPreferences {},
            #[route("/onboarding/bundle-picker")]
            OnboardingBundlePicker {},
            #[route("/onboarding/bundles")]
            OnboardingBundles {},
            #[route("/onboarding/summary")]
            OnboardingSummary {},
        #[end_layout]
        
        #[layout(AppShell)]
            #[route("/app")]
            Home {},
            #[route("/app/clusters")]
            Clusters {},

            #[layout(ClusterShell)]
                #[route("/app/clusters/:cluster_id")]
                ClusterOverview { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/logs")]
                ClusterLogs { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/process")]
                ProcessLogs { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/screenshots")]
                ClusterScreenshots { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/mods")]
                ClusterMods { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/shaders")]
                ClusterShaders { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/textures")]
                ClusterTextures { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/worlds")]
                ClusterWorlds { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/datapacks")]
                ClusterDataPacks { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/litematica")]
                ClusterLitematica { cluster_id: i64 },
                #[route("/app/clusters/:cluster_id/settings")]
                ClusterSettings { cluster_id: i64 },
            #[end_layout]

            #[route("/app/browser/:cluster_id/:package_type?:pick_cluster")]
            Browser { cluster_id: i64, package_type: String, pick_cluster: bool },
            #[route("/app/browser/:cluster_id/:package_type/package/:package_id?:add_to_cluster")]
            BrowserPackage {
                cluster_id: i64,
                package_type: String,
                package_id: String,
                add_to_cluster: bool,
            },
            #[route("/app/wardrobe")]
            Wardrobe {},
            #[route("/app/stats")]
            Stats {},
            #[route("/app/debug")]
            Debug {},

            #[layout(SettingsShell)]
                #[route("/app/settings/appearance")]
                SettingsAppearance {},
                #[route("/app/settings/appearance/theme/:id")]
                SettingsThemeEditor { id: String },
                #[route("/app/settings/minecraft")]
                SettingsMinecraft {},
                #[route("/app/settings/accounts")]
                SettingsAccounts {},
                #[route("/app/settings/launcher")]
                SettingsLauncher {},
                #[route("/app/settings/java")]
                SettingsJava {},
                #[route("/app/settings/storage")]
                SettingsStorage {},
                #[route("/app/settings/apis")]
                SettingsApis {},
                #[route("/app/settings/language")]
                SettingsLanguage {},
                #[route("/app/settings/developer")]
                SettingsDeveloper {},
                #[route("/app/settings/changelog")]
                SettingsChangelog {},
                // #[route("/app/settings/feedback")]
                // SettingsFeedback {},
            #[end_layout]
        #[end_layout]

        #[route("/:..path")]
        NotFound { path: Vec<String> },
}

impl Route {
    pub fn title(&self) -> String {
        let title = match self {
            Route::Startup { .. } => t("birdclient.routes.startup"),
            Route::Relocating { .. } => t("birdclient.routes.relocating"),
            Route::OnboardingWelcome { .. } => t("birdclient.routes.onboarding_welcome"),
            Route::OnboardingLocation { .. } => t("birdclient.routes.onboarding_location"),
            Route::OnboardingTerms { .. } => t("birdclient.routes.onboarding_terms"),
            Route::OnboardingMigration { .. } => t("birdclient.routes.onboarding_migration"),
            Route::OnboardingLanguage { .. } => t("birdclient.routes.onboarding_language"),
            Route::OnboardingAccount { .. } => t("birdclient.routes.onboarding_account"),
            Route::OnboardingPreferences { .. } => t("birdclient.routes.onboarding_preferences"),
            Route::OnboardingBundlePicker { .. } => {
                t("birdclient.routes.onboarding_bundle_picker")
            }
            Route::OnboardingBundles { .. } => t("birdclient.routes.onboarding_bundles"),
            Route::OnboardingSummary { .. } => t("birdclient.routes.onboarding_summary"),
            Route::Home { .. } => t("birdclient.routes.home"),
            Route::Clusters { .. } => t("birdclient.routes.clusters"),
            Route::ClusterOverview { .. } => t("birdclient.routes.cluster_overview"),
            Route::ClusterLogs { .. } => t("birdclient.routes.cluster_logs"),
            Route::ProcessLogs { .. } => t("birdclient.routes.process_logs"),
            Route::ClusterScreenshots { .. } => t("birdclient.routes.cluster_screenshots"),
            Route::ClusterMods { .. } => t("birdclient.routes.cluster_mods"),
            Route::ClusterShaders { .. } => t("birdclient.routes.cluster_shaders"),
            Route::ClusterTextures { .. } => t("birdclient.routes.cluster_textures"),
            Route::ClusterWorlds { .. } => t("birdclient.routes.cluster_worlds"),
            Route::ClusterDataPacks { .. } => t("birdclient.routes.cluster_data_packs"),
            Route::ClusterLitematica { .. } => t("birdclient.routes.cluster_litematica"),
            Route::ClusterSettings { .. } => t("birdclient.routes.cluster_settings"),
            Route::Browser { .. } => t("birdclient.routes.browser"),
            Route::BrowserPackage { .. } => t("birdclient.routes.browser_package"),
            Route::Wardrobe { .. } => t("birdclient.routes.wardrobe"),
            Route::Stats { .. } => t("birdclient.routes.stats"),
            Route::Debug { .. } => t("birdclient.routes.debug"),
            Route::SettingsAppearance { .. } => t("birdclient.routes.settings_appearance"),
            Route::SettingsThemeEditor { .. } => t("birdclient.routes.settings_theme_editor"),
            Route::SettingsMinecraft { .. } => t("birdclient.routes.settings_minecraft"),
            Route::SettingsAccounts { .. } => t("birdclient.routes.settings_accounts"),
            Route::SettingsLauncher { .. } => t("birdclient.routes.settings_launcher"),
            Route::SettingsJava { .. } => t("birdclient.routes.settings_java"),
            Route::SettingsStorage { .. } => t("birdclient.routes.settings_storage"),
            Route::SettingsApis { .. } => t("birdclient.routes.settings_apis"),
            Route::SettingsLanguage { .. } => t("birdclient.routes.settings_language"),
            Route::SettingsDeveloper { .. } => t("birdclient.routes.settings_developer"),
            Route::SettingsChangelog { .. } => t("birdclient.routes.settings_changelog"),
            // Route::SettingsFeedback { .. } => "Feedback".to_string(),
            Route::NotFound { .. } => t("birdclient.routes.not_found"),
        };
        title.to_string()
    }
}

pub fn router() -> impl IntoElement {
    Router::<Route>::new(|| RouterConfig::default().with_initial_path(Route::Startup {}))
}

/// `RouterContext::current` and pushing a `Route` both read a component context, which global
/// tasks don't have, so this only passes route strings
pub fn push_from_global_task(router: &freya::router::RouterContext, route: &Route) {
    let target = route.to_string();
    if router.full_route_string() != target {
        let _ = router.push(freya::router::NavigationTarget::<String>::Internal(target));
    }
}

