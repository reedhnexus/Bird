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
            mc_version
                .strip_prefix(line)
                .is_some_and(|rest| rest.is_empty() || (*line == "26.4" && rest.starts_with('.')))
        })
        .map(|(_, config, plus)| (*config, *plus))
}

const CONFIG: &str = "birdconfig.jar";
const PLUS: &str = "birdplus.jar";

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
        let m: serde_json::Value = serde_json::from_slice(raw)?;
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
                    let inner: serde_json::Value = serde_json::from_slice(&manifest)?;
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
        ensure!(path.is_file(), "check {}", path.display());
        if inspect(&path)
            .await
            .with_context(|| format!("check {}", path.display()))?
        {
            park.push(path);
        } else {
            ensure!(
                !required.iter().any(|(n, _)| name.eq_ignore_ascii_case(n)),
                "reserved file name: {}",
                path.display()
            );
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
