//! Persistent, account-scoped skins for Novex offline profiles.
//!
//! These files are local assets. Sharing them with other players requires the
//! separate Novex cosmetics service and is intentionally not implied here.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{McError, McResult, SkinVariant};

const MAX_SKIN_BYTES: usize = 2 * 1024 * 1024;
const MAX_SKIN_NAME_CHARS: usize = 40;
static LOCAL_SKIN_LOCK: LazyLock<tokio::sync::Mutex<()>> =
    LazyLock::new(|| tokio::sync::Mutex::new(()));

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalSkin {
    pub id: String,
    pub name: String,
    pub variant: SkinVariant,
    pub file_name: String,
}

fn account_dir(account: Uuid) -> McResult<PathBuf> {
    oneclient_common::paths::local_skins_dir()
        .map(|root| root.join(account.to_string()))
        .map_err(|err| McError::Minecraft(err.to_string()))
}

fn index_path(account: Uuid) -> McResult<PathBuf> {
    Ok(account_dir(account)?.join("index.json"))
}

async fn read_index(account: Uuid) -> McResult<Vec<LocalSkin>> {
    let path = index_path(account)?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    let bytes = polyio::read(&path)
        .await
        .map_err(|err| McError::Minecraft(format!("could not read local skin index: {err}")))?;
    serde_json::from_slice(&bytes)
        .map_err(|err| McError::Minecraft(format!("invalid local skin index: {err}")))
}

async fn write_index(account: Uuid, skins: &[LocalSkin]) -> McResult<()> {
    let path = index_path(account)?;
    let parent = path.parent().ok_or_else(|| {
        McError::Minecraft("local skin index has no parent directory".into())
    })?;
    polyio::create_dir_all(parent)
        .await
        .map_err(|err| McError::Minecraft(err.to_string()))?;
    let bytes = serde_json::to_vec_pretty(skins)
        .map_err(|err| McError::Minecraft(err.to_string()))?;
    polyio::write(&path, &bytes)
        .await
        .map_err(|err| McError::Minecraft(err.to_string()))
}

fn validate_skin_png(bytes: &[u8]) -> McResult<()> {
    if bytes.len() > MAX_SKIN_BYTES {
        return Err(McError::Minecraft("skin PNG exceeds the 2 MiB limit".into()));
    }
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|err| McError::Minecraft(format!("invalid skin PNG: {err}")))?;
    let (width, height) = image::GenericImageView::dimensions(&image);
    if width != 64 || !matches!(height, 32 | 64) {
        return Err(McError::Minecraft(format!(
            "skin dimensions must be 64x64 or 64x32, got {width}x{height}"
        )));
    }
    Ok(())
}

/// Copy a validated Minecraft skin into Novex's account-scoped local library.
pub async fn save_local_skin(
    account: Uuid,
    source: &Path,
    name: &str,
    variant: SkinVariant,
) -> McResult<LocalSkin> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_SKIN_NAME_CHARS {
        return Err(McError::Minecraft(format!(
            "skin name must contain 1-{MAX_SKIN_NAME_CHARS} characters"
        )));
    }
    let bytes = polyio::read(source)
        .await
        .map_err(|err| McError::Minecraft(format!("could not read skin file: {err}")))?;
    validate_skin_png(&bytes)?;

    let _guard = LOCAL_SKIN_LOCK.lock().await;
    let mut skins = read_index(account).await?;
    let id = Uuid::new_v4().to_string();
    let file_name = format!("{id}.png");
    let directory = account_dir(account)?;
    polyio::create_dir_all(&directory)
        .await
        .map_err(|err| McError::Minecraft(err.to_string()))?;
    polyio::write(&directory.join(&file_name), &bytes)
        .await
        .map_err(|err| McError::Minecraft(err.to_string()))?;

    let skin = LocalSkin {
        id,
        name: name.to_string(),
        variant,
        file_name,
    };
    skins.push(skin.clone());
    if let Err(err) = write_index(account, &skins).await {
        let _ = std::fs::remove_file(directory.join(&skin.file_name));
        return Err(err);
    }
    Ok(skin)
}

/// List skins saved for one local Novex account.
pub async fn list_local_skins(account: Uuid) -> McResult<Vec<LocalSkin>> {
    let _guard = LOCAL_SKIN_LOCK.lock().await;
    read_index(account).await
}

/// Remove a skin from the local library without affecting other accounts.
pub async fn delete_local_skin(account: Uuid, skin_id: &str) -> McResult<()> {
    let _guard = LOCAL_SKIN_LOCK.lock().await;
    let mut skins = read_index(account).await?;
    let Some(index) = skins.iter().position(|skin| skin.id == skin_id) else {
        return Err(McError::Minecraft("local skin was not found".into()));
    };
    let skin = skins.remove(index);
    write_index(account, &skins).await?;
    let expected_file_name = format!("{}.png", Uuid::parse_str(&skin.id)
        .map_err(|_| McError::Minecraft("local skin index contains an invalid ID".into()))?);
    if skin.file_name != expected_file_name {
        return Err(McError::Minecraft("local skin index contains an unsafe file name".into()));
    }
    let path = account_dir(account)?.join(expected_file_name);
    if path.exists() {
        std::fs::remove_file(path).map_err(|err| McError::Minecraft(err.to_string()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_with_dimensions(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::new(width, height);
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("encode test PNG");
        bytes.into_inner()
    }

    #[test]
    fn accepts_supported_skin_dimensions() {
        assert!(validate_skin_png(&png_with_dimensions(64, 64)).is_ok());
        assert!(validate_skin_png(&png_with_dimensions(64, 32)).is_ok());
    }

    #[test]
    fn rejects_wrong_dimensions_and_non_png_data() {
        assert!(validate_skin_png(&png_with_dimensions(128, 128)).is_err());
        assert!(validate_skin_png(b"not a png").is_err());
    }

    #[test]
    fn rejects_oversized_skin_files() {
        let mut bytes = png_with_dimensions(64, 64);
        bytes.resize(MAX_SKIN_BYTES + 1, 0);
        assert!(validate_skin_png(&bytes).is_err());
    }
}
