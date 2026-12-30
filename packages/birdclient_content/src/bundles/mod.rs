// A regular override so a manual enable clears it across categories.
pub const IMPORTED_OFF: &str = "bird.imported-disabled";
mod error;
pub(crate) mod install;
mod manager;
mod manifest;
mod optional;
pub(crate) mod overrides;
pub(crate) mod polymrpack;
mod types;
mod updates;

pub use error::BundleError;
pub use install::{
    apply_imported_disables,
    can_undo_artifact, clusters_sharing_artifact, clusters_sharing_global_folders, delete_artifact,
    detach_undo_artifacts, effective_enabled, enabled_bundle_bytes, enabled_bundle_projects,
    extract_bundle_overrides_for_cluster, heal_bundle_activity, hidden_bundle_hashes,
    inherit_bundle_choices, install_bundle, install_cluster_bundles, install_enabled_bundle_files,
    install_package_from_bundle, list_cluster_bundle_overrides, on_user_disable_artifact,
    on_user_enable_artifact, on_user_remove_artifact, pending_bundle_choices,
    remove_artifact_from_cluster, set_artifact_enabled_to, set_bundle_choices,
    set_bundle_package_enabled, set_bundle_package_opt_in, set_bundle_package_override,
    set_bundle_package_overrides, set_bundle_package_removed, taken_bundle_names,
    wanted_bundle_files,
};
pub use manager::{Bundle, BundlesManager};
pub use manifest::BundleManifest as RemoteBundleManifest;
pub use optional::{
    PendingOptionalMod, pending_optional_mods, resolve_optional_mods, skip_optional_mods,
};
pub use overrides::bundle_override_paths;
pub(crate) use updates::compare_version_like;
pub use types::{
    ApplyBundleUpdatesResult, BundleArchive, BundleFile, BundleFileKind, BundleFileType,
    BundleManifest, BundleOptionalPackage, BundlePackageAddition, BundlePackageRemoval,
    BundlePackageUpdate, BundleUpdateCheckResult, BundleWithUpdateStatus, FileUpdateStatus,
};
pub use updates::{
    BUNDLE_APPLY_BUDGET, Prefetches, apply_bundle_updates, apply_bundle_updates_with,
    check_bundle_updates, cluster_has_bundle_content, get_bundles_with_update_status,
    prefetch_bundle_updates,
};

// Only profiles with a verified replacement may omit upstream dependencies.
pub fn bird_pair_supported(version: &str, loader: birdclient_common::domain::GameLoader) -> bool {
    use birdclient_common::domain::GameLoader::*;
    match loader {
        Ornithe => version == "1.8.9",
        Fabric => matches!(version, "1.21.1"|"1.21.11"|"26.1.2"|"26.2"|"26.3"|"26.4")
            || version.strip_prefix("26.4.").is_some_and(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())),
        _ => false,
    }
}

pub fn bird_component(value: &str) -> bool {
    let name = value.rsplit(['/', '\\']).next().unwrap_or(value).to_ascii_lowercase();
    matches!(name.as_str(), "iw9mzi4a" | "aibbivmj") ||
        ["oneconfig","polyplus","birdconfig","birdplus","bird config","bird plus"].iter().any(|prefix| {
            name.strip_prefix(prefix).is_some_and(|tail| {
                let tail = tail.strip_suffix(".disabled").unwrap_or(tail);
                tail.is_empty() || tail == ".jar" || (tail.ends_with(".jar") &&
                    tail.strip_prefix(['-', '_', ' ']).is_some_and(|s| s.starts_with(|c:char| c.is_ascii_digit()) || s.starts_with("fabric-") || s.starts_with("ornithe-")))
            })
        })
}

pub fn bird_dependency(path: &str) -> bool {
    let lower = path.rsplit(['/', '\\']).next().unwrap_or(path).to_ascii_lowercase();
    let stem = lower.split(['-', '+', '.']).next().unwrap_or_default();
    matches!(stem, "polycompose"|"polyhitbox"|"polycrosshair"|"polynametag"|"polytime"|"polytype"|"polysprint"|"polyweather"|"polyblur"|"polydium"|"polyzoom"|"overflowanimations"|"overflowparticles"|"particles"|"particlesmod"|"particle_core"|"oneconfigloader")
        || lower.starts_with("fabric-api-") || lower.starts_with("fabric-language-kotlin-")
}
