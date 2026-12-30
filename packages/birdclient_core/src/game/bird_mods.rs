use anyhow::{Context, ensure};
use std::path::Path;
use tokio::fs;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// (Minecraft version prefix, BirdConfig, BirdPlus)
const BIRD_MODS: &[(&str, &[u8], &[u8])] = &[
    (
        "1.21.11",
        include_bytes!("../../assets/birdconfig-1.21.11.jar"),
        include_bytes!("../../assets/birdplus-1.21.11.jar"),
    ),
    (
        "26.4",
        include_bytes!("../../assets/birdconfig-26.4.jar"),
        include_bytes!("../../assets/birdplus-26.4.jar"),
    ),
];

pub(super) fn bird_mods_for(mc_version: &str) -> Option<(&'static [u8], &'static [u8])> {
    BIRD_MODS
        .iter()
        .find(|(line, _, _)| {
            mc_version.strip_prefix(line).is_some_and(|rest| {
                rest.is_empty()
                    || (*line == "26.4"
                        && rest.strip_prefix('.').is_some_and(|p| {
                            !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())
                        }))
            })
        })
        .map(|(_, config, plus)| (*config, *plus))
}

const CONFIG: &str = "birdconfig.jar";
const PLUS: &str = "birdplus.jar";

pub(super) fn reserved(name: &str) -> bool {
    name.eq_ignore_ascii_case(CONFIG) || name.eq_ignore_ascii_case(PLUS)
}

#[derive(serde::Deserialize)]
struct Artifact {
    url: String,
    sha1: String,
    sha512: String,
    size: u64,
    #[serde(default)]
    bird_sha512: String,
    #[serde(default)]
    bird_size: u64,
}

#[derive(serde::Deserialize)]
struct Version {
    loader: String,
    config: Artifact,
    plus: Artifact,
}

fn registry() -> anyhow::Result<std::collections::HashMap<String, Version>> {
    Ok(serde_json::from_str(include_str!(
        "../../assets/bird-versions.json"
    ))?)
}

fn remote(
    version: &str,
    loader: birdclient_common::domain::GameLoader,
) -> anyhow::Result<Option<Version>> {
    use birdclient_common::domain::GameLoader;
    let key = match loader {
        GameLoader::Fabric => "fabric",
        GameLoader::Ornithe => "ornithe",
        _ => return Ok(None),
    };
    Ok(registry()?.remove(version).filter(|v| v.loader == key))
}

pub(super) fn manages_pair(cluster: &crate::clusters::Cluster) -> bool {
    birdclient_content::bundles::bird_pair_supported(cluster.mc_version.trim(), cluster.mc_loader)
}

// Each recipe references the exact upstream file whose hash was verified.
// Copy unchanged ZIP records and substitute the branding records and directory.
fn overlay(version: &str, name: &str) -> anyhow::Result<&'static [u8]> {
    match (version, name) {
        ("1.8.9", CONFIG) => Ok(include_bytes!("../../assets/overlays/config-1.8.9.bin")),
        ("1.8.9", PLUS) => Ok(include_bytes!("../../assets/overlays/plus-1.8.9.bin")),
        ("1.21.1", CONFIG) => Ok(include_bytes!("../../assets/overlays/config-1.21.1.bin")),
        ("1.21.1", PLUS) => Ok(include_bytes!("../../assets/overlays/plus-1.21.1.bin")),
        ("26.1.2", CONFIG) => Ok(include_bytes!("../../assets/overlays/config-26.1.2.bin")),
        ("26.1.2", PLUS) => Ok(include_bytes!("../../assets/overlays/plus-26.1.2.bin")),
        ("26.2", CONFIG) => Ok(include_bytes!("../../assets/overlays/config-26.2.bin")),
        ("26.2", PLUS) => Ok(include_bytes!("../../assets/overlays/plus-26.2.bin")),
        ("26.3", CONFIG) => Ok(include_bytes!("../../assets/overlays/config-26.3.bin")),
        ("26.3", PLUS) => Ok(include_bytes!("../../assets/overlays/plus-26.3.bin")),
        _ => anyhow::bail!("No Bird overlay for {version} {name}"),
    }
}

fn apply_overlay(
    source: &[u8],
    mut patch: &[u8],
    size: u64,
    expected: &str,
) -> anyhow::Result<Vec<u8>> {
    use sha2::{Digest, Sha512};
    let size = usize::try_from(size)?;
    let mut out = Vec::with_capacity(size);
    while !patch.is_empty() {
        let header = patch.get(..12).context("truncated overlay")?;
        let number = |i: usize| u32::from_le_bytes(header[i..i + 4].try_into().unwrap()) as usize;
        let (at, count, length) = (number(0), number(4), number(8));
        ensure!(count + length <= size - out.len(), "invalid overlay length");
        out.extend_from_slice(source.get(at..at + count).context("invalid source range")?);
        out.extend_from_slice(patch.get(12..12 + length).context("invalid asset range")?);
        patch = &patch[12 + length..];
    }
    ensure!(
        out.len() == size && polyio::to_hex(&Sha512::digest(&out)) == expected,
        "Bird artwork verification failed"
    );
    Ok(out)
}

async fn valid_bytes(path: &Path, size: u64, expected: &str) -> anyhow::Result<Option<Vec<u8>>> {
    use sha2::{Digest, Sha512};
    if !fs::metadata(path)
        .await
        .is_ok_and(|m| m.is_file() && m.len() == size)
    {
        return Ok(None);
    }
    let bytes = fs::read(path).await?;
    let (bytes, digest) = tokio::task::spawn_blocking(move || {
        let digest = polyio::to_hex(&Sha512::digest(&bytes));
        (bytes, digest)
    })
    .await?;
    Ok((digest == expected).then_some(bytes))
}

async fn obtain(
    ctx: &birdclient_content::ContentCtx,
    dir: &Path,
    version: &str,
    name: &str,
    artifact: &Artifact,
) -> anyhow::Result<Vec<u8>> {
    if let Some(bytes) =
        valid_bytes(&dir.join(name), artifact.bird_size, &artifact.bird_sha512).await?
    {
        return Ok(bytes);
    }
    let patch = overlay(version, name)?;
    let source = upstream(ctx, name, artifact).await?;
    let size = artifact.bird_size;
    let digest = artifact.bird_sha512.clone();
    tokio::task::spawn_blocking(move || apply_overlay(&source, patch, size, &digest)).await?
}

async fn upstream(
    ctx: &birdclient_content::ContentCtx,
    name: &str,
    artifact: &Artifact,
) -> anyhow::Result<Vec<u8>> {
    // Reuse the original managed by the bundle installer, without editing its cache.
    if let Ok(Some(row)) =
        birdclient_db::dao::artifact::get_artifact_by_hash(&ctx.db, &artifact.sha1).await
        && let Ok(source) = birdclient_content::packages::store::artifact_absolute_path(&row.path)
        && let Some(bytes) = valid_bytes(&source, artifact.size, &artifact.sha512).await?
    {
        return Ok(bytes);
    }
    let cache = birdclient_common::paths::caches_dir()?.join("bird-core");
    fs::create_dir_all(&cache).await?;
    let path = cache.join(format!("{}.jar", artifact.sha512));
    if let Some(bytes) = valid_bytes(&path, artifact.size, &artifact.sha512).await? {
        return Ok(bytes);
    }
    let expected = polyio::Checksum::sha1(&artifact.sha1);
    ensure!(
        expected.is_well_formed() && artifact.url.starts_with("https://cdn.modrinth.com/data/"),
        "Invalid {name} source"
    );
    let tmp = cache.join(format!("{}.part", uuid::Uuid::new_v4()));
    let result = async {
        birdclient_net::download_verified(
            &ctx.net,
            &ctx.events,
            &artifact.url,
            &tmp,
            Some(&expected),
            artifact.size,
            None,
        )
        .await
        .with_context(|| format!("Could not download {name}"))?;
        let bytes = valid_bytes(&tmp, artifact.size, &artifact.sha512)
            .await?
            .context("Bird component failed SHA-512 verification")?;
        fs::rename(&tmp, &path).await?;
        Ok(bytes)
    }
    .await;
    if result.is_err() {
        let _ = fs::remove_file(tmp).await;
    }
    result
}

pub(super) async fn prepare(
    ctx: &birdclient_content::ContentCtx,
    dir: &Path,
    version: &str,
    loader: birdclient_common::domain::GameLoader,
) -> anyhow::Result<()> {
    if loader == birdclient_common::domain::GameLoader::Fabric
        && let Some(pair) = bird_mods_for(version)
    {
        return install(dir, pair).await;
    }
    if let Some(spec) = remote(version, loader)? {
        let (config, plus) = tokio::try_join!(
            obtain(ctx, dir, version, CONFIG, &spec.config),
            obtain(ctx, dir, version, PLUS, &spec.plus),
        )?;
        return install(dir, (&config, &plus)).await;
    }
    // On version switches, retire only exact copies of our own managed artifacts.
    // Never move an unrecognized user JAR on a catalog-only profile.
    for (index, name) in [CONFIG, PLUS].iter().enumerate() {
        let path = dir.join(name);
        if !path.is_file() {
            continue;
        }
        let mut ours = false;
        for (_, config, plus) in BIRD_MODS {
            if matches_bytes(&path, if index == 0 { config } else { plus }).await? {
                ours = true;
                break;
            }
        }
        if !ours {
            let digest = polyio::sha512_file(&path).await?;
            ours = registry()?
                .values()
                .any(|v| v.config.bird_sha512 == digest || v.plus.bird_sha512 == digest);
        }
        if ours {
            let backup = dir.join(format!(".bird-disabled-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&backup).await?;
            fs::rename(path, backup.join(format!("{name}.disabled"))).await?;
        }
    }
    // A newer catalog may know a version this executable predates.
    // Do not inject binaries compiled for another Minecraft version.
    tracing::warn!(version, %loader, "Using the version's native bundle instead of a pinned Bird pair");
    Ok(())
}

fn conflict(id: &str) -> bool {
    matches!(
        id.to_ascii_lowercase().as_str(),
        "polyplus" | "oneconfig" | "oneconfigv1" | "oneconfigbootstrap"
    )
}

async fn matches_bytes(path: &Path, expected: &[u8]) -> anyhow::Result<bool> {
    let mut file = fs::File::open(path).await?;
    if file.metadata().await?.len() != expected.len() as u64 {
        return Ok(false);
    }
    let mut buf = vec![0; 65536];
    for chunk in expected.chunks(buf.len()) {
        file.read_exact(&mut buf[..chunk.len()]).await?;
        if &buf[..chunk.len()] != chunk {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn inspect(path: &Path) -> anyhow::Result<bool> {
    let entries = polyio::read_zip_file_entries(path, |n| n == "fabric.mod.json").await?;
    ensure!(entries.len() <= 1, "duplicate Fabric manifests");
    if let Some((_, raw)) = entries.first() {
        let m: serde_json::Value =
            serde_json::from_slice(raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(raw))?;
        let id = m["id"].as_str().context("missing Fabric mod ID")?;
        if conflict(id) {
            return Ok(true);
        }
        if let Some(ids) = m["provides"].as_array() {
            ensure!(
                !ids.iter().filter_map(|x| x.as_str()).any(conflict),
                "another mod provides a Bird dependency ID"
            );
        }
        if let Some(nested) = m["jars"].as_array() {
            let mut jars =
                polyio::ZipEntryCursor::open(path, |name| name.ends_with(".jar")).await?;
            for item in nested {
                let name = item["file"].as_str().context("invalid nested JAR name")?;
                let bytes = jars
                    .read(name)
                    .await
                    .with_context(|| format!("cannot inspect {name}"))?;
                for (_, manifest) in
                    polyio::read_zip_bytes_entries(bytes, |n| n == "fabric.mod.json").await?
                {
                    let inner: serde_json::Value = serde_json::from_slice(
                        manifest
                            .strip_prefix(&[0xef, 0xbb, 0xbf])
                            .unwrap_or(&manifest),
                    )?;
                    ensure!(
                        !conflict(inner["id"].as_str().context("missing nested mod ID")?)
                            && !inner["provides"].as_array().is_some_and(|ids| ids
                                .iter()
                                .filter_map(|x| x.as_str())
                                .any(conflict)),
                        "contains {name}; disable its parent mod"
                    );
                }
            }
        }
        return Ok(false);
    }
    let name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    Ok(["polyplus", "oneconfig"]
        .iter()
        .any(|prefix| name.starts_with(prefix)))
}

// Originals may be hard links into the shared content cache. Never truncate them.
pub(super) async fn install(dir: &Path, pair: (&[u8], &[u8])) -> anyhow::Result<()> {
    fs::create_dir_all(dir).await?;
    let required = [(CONFIG, pair.0), (PLUS, pair.1)];
    let mut park = Vec::new();
    let mut entries = fs::read_dir(dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        if let Some(name) = path.file_name().and_then(|s| s.to_str())
            && name.to_ascii_lowercase().ends_with(".jar.disabled")
            && birdclient_content::bundles::bird_component(name)
            && !entry.file_type().await?.is_dir()
        {
            park.push(path);
            continue;
        }
        if !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("jar"))
        {
            continue;
        }
        let name = entry.file_name();
        if let Some((_, bytes)) = required.iter().find(|(n, _)| name == *n)
            && entry.file_type().await?.is_file()
            && matches_bytes(&path, bytes).await?
        {
            continue;
        }
        if reserved(&name.to_string_lossy()) {
            let ty = entry.file_type().await?;
            ensure!(
                ty.is_file() || ty.is_symlink(),
                "Cannot repair {}",
                path.display()
            );
            // The reserved file may be truncated or otherwise unreadable as a ZIP.
            park.push(path);
            continue;
        }
        ensure!(path.is_file(), "check {}", path.display());
        if inspect(&path)
            .await
            .with_context(|| format!("check {}", path.display()))?
        {
            park.push(path);
        }
    }
    if !park.is_empty() {
        let backup = dir.join(format!(".bird-disabled-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&backup).await?;
        for path in park {
            let mut name = path.file_name().context("missing filename")?.to_owned();
            name.push(".disabled");
            fs::rename(&path, backup.join(name))
                .await
                .with_context(|| format!("cannot disable {}", path.display()))?;
        }
    }
    for (name, data) in required {
        let path = dir.join(name);
        if !fs::try_exists(&path).await? {
            let tmp = dir.join(format!(".bird-{}.tmp", uuid::Uuid::new_v4()));
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&tmp)
                .await?;
            file.write_all(data).await?;
            file.sync_all().await?;
            drop(file);
            fs::rename(tmp, &path)
                .await
                .with_context(|| format!("cannot install {name}"))?;
        }
        ensure!(
            matches_bytes(&path, data).await?,
            "{name} failed verification"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_names() {
        use birdclient_content::bundles::bird_component;
        for n in ["AibBIVmj","Iw9mZi4a","mods/OneConfig-26.2-fabric.jar","PolyPlus-2.jar","BirdPlus.jar.disabled"] {
            assert!(bird_component(n), "{n}");
        }
        assert!(!bird_component("oneconfig-addon.jar"));
    }

    #[tokio::test]
    async fn restores_disabled_pair() -> anyhow::Result<()> {
        let temp = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()); fs::create_dir_all(&temp).await?;
        let dir = temp.as_path();
        fs::write(dir.join("birdplus.jar.disabled"), b"old").await?;
        fs::write(dir.join("birdconfig.jar.disabled"), b"old").await?;
        fs::write(dir.join("other.jar.disabled"), b"other").await?;
        install(dir, (b"config", b"plus")).await?;
        assert_eq!(fs::read(dir.join(PLUS)).await?, b"plus");
        assert_eq!(fs::read(dir.join(CONFIG)).await?, b"config");
        assert!(dir.join("other.jar.disabled").exists());
        assert!(!dir.join("birdplus.jar.disabled").exists());
        fs::remove_dir_all(dir).await?;
        Ok(())
    }
    #[test]
    fn invalid_overlay_is_rejected() {
        assert!(apply_overlay(&[], &[1, 2], 1, "").is_err());
        assert!(apply_overlay(&[], &[0; 12], 0, "incorrect").is_err());
    }

    #[test]
    fn pins_are_loader_specific() {
        use birdclient_common::domain::GameLoader::*;
        for v in ["1.21.1", "1.21.11", "26.1.2", "26.2", "26.3", "26.4.1"] {
            let spec = remote(v, Fabric).unwrap().unwrap();
            assert_eq!(spec.plus.sha512.len(), 128);
            assert_eq!(spec.config.sha512.len(), 128);
            assert!(remote(v, Ornithe).unwrap().is_none());
        }
        assert!(remote("1.8.9", Ornithe).unwrap().is_some());
        assert!(remote("26.2", Vanilla).unwrap().is_none());
        assert!(remote("26.20", Fabric).unwrap().is_none());
    }

    #[tokio::test]
    async fn real_bundles_when_available() -> anyhow::Result<()> {
        let Some(location) = std::env::var_os("BIRD_TEST_FIXTURES") else {
            return Ok(());
        };
        let root = Path::new(&location);
        assert!(!inspect(&root.join("macos.jar")).await?);
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        for (version, spec) in registry()? {
            if spec.plus.bird_size == 0 {
                continue;
            }
            for (key, name, entry) in [("config", CONFIG, spec.config), ("plus", PLUS, spec.plus)] {
                let path = root.join(format!("{key}-{version}.jar"));
                let bytes = valid_bytes(&path, entry.size, &entry.sha512)
                    .await?
                    .unwrap();
                let result = apply_overlay(
                    &bytes,
                    overlay(&version, name)?,
                    entry.bird_size,
                    &entry.bird_sha512,
                )?;
                fs::create_dir_all(&dir).await?;
                fs::write(dir.join(name), result).await?;
                assert!(inspect(&dir.join(name)).await?);
            }
        }
        fs::remove_dir_all(dir).await?;
        Ok(())
    }

    #[tokio::test]
    async fn repair_reserved_files_without_touching_other_mods() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        fs::create_dir_all(&dir).await?;
        fs::write(dir.join(PLUS), b"bad zip").await?;
        fs::write(dir.join("notes.txt"), b"keep").await?;
        let pair: (&[u8], &[u8]) = (b"config", b"plus");
        install(&dir, pair).await?;
        fs::remove_file(dir.join(CONFIG)).await?;
        install(&dir, pair).await?;
        assert_eq!(fs::read(dir.join(CONFIG)).await?, pair.0);
        assert_eq!(fs::read(dir.join(PLUS)).await?, pair.1);
        assert_eq!(fs::read(dir.join("notes.txt")).await?, b"keep");
        fs::remove_dir_all(dir).await?;
        Ok(())
    }

    #[tokio::test]
    async fn bird_pair_is_required_and_reversible() -> anyhow::Result<()> {
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let pair = bird_mods_for("1.21.11").unwrap();
        assert!(bird_mods_for("1.21.1").is_none());
        assert!(bird_mods_for("26.4.1").is_some());
        install(&dir, pair).await?;
        fs::rename(dir.join(CONFIG), dir.join("other-name.jar")).await?;
        fs::rename(dir.join(PLUS), dir.join("original.jar")).await?;
        install(&dir, pair).await?;
        install(&dir, pair).await?;
        assert!(!dir.join("original.jar").exists());
        let mut entries = fs::read_dir(&dir).await?;
        let mut found = false;
        while let Some(entry) = entries.next_entry().await? {
            if entry.file_type().await?.is_dir() {
                assert!(matches_bytes(&entry.path().join("original.jar.disabled"), pair.1).await?);
                assert!(
                    matches_bytes(&entry.path().join("other-name.jar.disabled"), pair.0).await?
                );
                found = true;
            }
        }
        assert!(found);
        let next = bird_mods_for("26.4").unwrap();
        install(&dir, next).await?;
        assert!(matches_bytes(&dir.join(CONFIG), next.0).await?);
        assert!(matches_bytes(&dir.join(PLUS), next.1).await?);
        fs::write(dir.join("locked.jar"), b"broken").await?;
        assert!(install(&dir, pair).await.is_err());
        fs::remove_dir_all(dir).await?;
        Ok(())
    }
}

pub(crate) async fn enroll(state: &crate::state::LauncherState, cluster: &crate::clusters::Cluster) -> anyhow::Result<()> {
    let db = &state.services.db;
    if !cluster.uses_bundles() {
        birdclient_db::dao::cluster::set_takes_bundles(db, cluster.id).await?;
    }
    let off = birdclient_db::dao::cluster_bundle::list_overrides(db, cluster.id).await?;
    for row in birdclient_db::dao::cluster_bundle::list_bundle_tracked(db, cluster.id).await? {
        if off.iter().any(|o| o.bundle_name == birdclient_content::bundles::IMPORTED_OFF &&
            (row.package_id.as_ref() == Some(&o.package_id) || row.hash == o.package_id)) {
            continue;
        }
        if row.enabled == 0 && birdclient_content::bundles::bird_dependency(&row.cluster_file_name)
            && !birdclient_content::bundles::bird_component(&row.cluster_file_name) {
            birdclient_db::dao::artifact::set_enabled_for_hash(db, &row.hash, 1, &[cluster.id]).await?;
        }
    }
    Ok(())
}

pub(crate) async fn provision(state: &crate::state::LauncherState, cluster: &crate::clusters::Cluster) -> anyhow::Result<()> {
    if !manages_pair(cluster) || super::is_running(state, cluster.id) { return Ok(()); }
    let dir = birdclient_common::paths::cluster_mods_dir(&cluster.folder_name)?;
    let ctx = state.services.content();
    enroll(state, cluster).await?;
    {
        let _guard = super::shared_dir::lock_mods_sync(cluster.id).await;
        if super::is_running(state, cluster.id) { return Ok(()); }
        prepare(&ctx, &dir, cluster.mc_version.trim(), cluster.mc_loader).await?;
    }
    state.bundles.ensure_profile(&ctx, cluster.mc_version.trim(), cluster.mc_loader).await?;
    if !super::is_running(state, cluster.id) {
        birdclient_content::bundles::install_cluster_bundles(cluster.id, &state.bundles, None, &ctx, None).await?;
    }
    Ok(())
}
