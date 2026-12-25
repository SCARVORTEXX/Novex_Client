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
    pub active: bool,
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
    let skins: Vec<LocalSkin> = serde_json::from_slice(&bytes)
        .map_err(|err| McError::Minecraft(format!("invalid local skin index: {err}")))?;
    validate_skin_index(&skins)?;
    Ok(skins)
}

fn validate_skin_index(skins: &[LocalSkin]) -> McResult<()> {
    let mut ids = std::collections::HashSet::with_capacity(skins.len());
    let mut active_count = 0usize;

    for skin in skins {
        expected_skin_file_name(skin)?;
        if !ids.insert(skin.id.as_str()) {
            return Err(McError::Minecraft(
                "local skin index contains duplicate IDs".into(),
            ));
        }
        if skin.name.trim().is_empty()
            || skin.name.chars().count() > MAX_SKIN_NAME_CHARS
        {
            return Err(McError::Minecraft(
                "local skin index contains an invalid skin name".into(),
            ));
        }
        if skin.active {
            active_count += 1;
        }
    }

    if active_count > 1 {
        return Err(McError::Minecraft(
            "local skin index contains more than one active skin".into(),
        ));
    }

    Ok(())
}

async fn write_index(account: Uuid, skins: &[LocalSkin]) -> McResult<()> {
    // Never persist malformed state, even if a future caller bypasses the
    // validation performed while reading or mutating the library.
    validate_skin_index(skins)?;

    let path = index_path(account)?;
    let parent = path.parent().ok_or_else(|| {
        McError::Minecraft("local skin index has no parent directory".into())
    })?;
    polyio::create_dir_all(parent)
        .await
        .map_err(|err| McError::Minecraft(err.to_string()))?;
    let bytes = serde_json::to_vec_pretty(skins)
        .map_err(|err| McError::Minecraft(err.to_string()))?;

    // Keep the last valid index if the process exits while persisting changes.
    // The temporary file lives beside the index so rename stays on one volume.
    let temporary = parent.join("index.json.tmp");
    if let Err(err) = polyio::write(&temporary, &bytes).await {
        let _ = std::fs::remove_file(&temporary);
        return Err(McError::Minecraft(format!(
            "could not stage local skin index: {err}"
        )));
    }
    if let Err(err) = std::fs::rename(&temporary, &path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(McError::Minecraft(format!(
            "could not commit local skin index: {err}"
        )));
    }
    Ok(())
}

fn expected_skin_file_name(skin: &LocalSkin) -> McResult<String> {
    let expected = format!(
        "{}.png",
        Uuid::parse_str(&skin.id)
            .map_err(|_| McError::Minecraft("local skin index contains an invalid ID".into()))?
    );
    if skin.file_name != expected {
        return Err(McError::Minecraft(
            "local skin index contains an unsafe file name".into(),
        ));
    }
    Ok(expected)
}

fn validate_skin_png(bytes: &[u8]) -> McResult<()> {
    // Reject oversized input before decoding so an arbitrary PNG cannot force
    // an unbounded read or image allocation in the launcher process.
    if bytes.len() > MAX_SKIN_BYTES {
        return Err(McError::Minecraft("skin PNG exceeds the 2 MiB limit".into()));
    }
    const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != PNG_SIGNATURE || &bytes[12..16] != b"IHDR" {
        return Err(McError::Minecraft("invalid skin PNG: missing PNG header".into()));
    }

    // Check dimensions from IHDR before invoking the decoder. A tiny crafted
    // PNG can otherwise advertise enormous dimensions and exhaust memory.
    let width = u32::from_be_bytes(bytes[16..20].try_into().expect("four-byte width"));
    let height = u32::from_be_bytes(bytes[20..24].try_into().expect("four-byte height"));
    if width != 64 || !matches!(height, 32 | 64) {
        return Err(McError::Minecraft(format!(
            "skin dimensions must be 64x64 or 64x32, got {width}x{height}"
        )));
    }

    image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .map_err(|err| McError::Minecraft(format!("invalid skin PNG: {err}")))?;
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
    // Check the file size before reading it into memory. Validation after the
    // read is still required because the file could change between these calls.
    let metadata = tokio::fs::metadata(source)
        .await
        .map_err(|err| McError::Minecraft(format!("could not inspect skin file: {err}")))?;
    if metadata.len() > MAX_SKIN_BYTES as u64 {
        return Err(McError::Minecraft("skin PNG exceeds the 2 MiB limit".into()));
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
        active: skins.is_empty(),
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
    let expected_file_name = expected_skin_file_name(&skin)?;
    if skin.active && let Some(next) = skins.first_mut() {
        next.active = true;
    }
    write_index(account, &skins).await?;
    let path = account_dir(account)?.join(expected_file_name);
    if path.exists() {
        std::fs::remove_file(path).map_err(|err| McError::Minecraft(err.to_string()))?;
    }
    Ok(())
}

/// Mark one saved skin as the active appearance for this local account.
pub async fn set_active_local_skin(account: Uuid, skin_id: &str) -> McResult<()> {
    let _guard = LOCAL_SKIN_LOCK.lock().await;
    let mut skins = read_index(account).await?;
    if !skins.iter().any(|skin| skin.id == skin_id) {
        return Err(McError::Minecraft("local skin was not found".into()));
    }
    for skin in &mut skins {
        skin.active = skin.id == skin_id;
    }
    write_index(account, &skins).await
}

async fn read_skin_file(account: Uuid, skin: &LocalSkin) -> McResult<(Vec<u8>, SkinVariant)> {
    let expected_file_name = expected_skin_file_name(skin)?;
    let path = account_dir(account)?.join(expected_file_name);
    // Files may be modified after import. Enforce the same bound before loading
    // them into memory, not only after the bytes have already been allocated.
    let metadata = tokio::fs::metadata(&path)
        .await
        .map_err(|err| McError::Minecraft(format!("could not inspect local skin file: {err}")))?;
    if metadata.len() > MAX_SKIN_BYTES as u64 {
        return Err(McError::Minecraft("skin PNG exceeds the 2 MiB limit".into()));
    }
    let bytes = polyio::read(&path)
        .await
        .map_err(|err| McError::Minecraft(format!("could not read local skin file: {err}")))?;
    validate_skin_png(&bytes)?;
    Ok((bytes, skin.variant.clone()))
}

/// Load one saved skin by its account-scoped library ID.
pub async fn load_local_skin(
    account: Uuid,
    skin_id: &str,
) -> McResult<Option<(Vec<u8>, SkinVariant)>> {
    let _guard = LOCAL_SKIN_LOCK.lock().await;
    let skins = read_index(account).await?;
    let Some(skin) = skins.iter().find(|skin| skin.id == skin_id) else {
        return Ok(None);
    };
    read_skin_file(account, skin).await.map(Some)
}

/// Load the active local skin bytes for the Minecraft preview/render pipeline.
pub async fn load_active_local_skin(
    account: Uuid,
) -> McResult<Option<(Vec<u8>, SkinVariant)>> {
    let _guard = LOCAL_SKIN_LOCK.lock().await;
    let skins = read_index(account).await?;
    let Some(skin) = skins.iter().find(|skin| skin.active) else {
        return Ok(None);
    };
    read_skin_file(account, skin).await.map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The launcher directory is process-global; serialize tests that redirect it.
    static TEST_LOCK: LazyLock<tokio::sync::Mutex<()>> =
        LazyLock::new(|| tokio::sync::Mutex::new(()));

    fn png_with_dimensions(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::new(width, height);
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(image)
            .write_to(&mut bytes, image::ImageFormat::Png)
            .expect("encode test PNG");
        bytes.into_inner()
    }

    #[test]
    fn rejects_oversized_png_dimensions_before_decoding() {
        let mut header = vec![0u8; 24];
        header[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
        header[12..16].copy_from_slice(b"IHDR");
        header[16..20].copy_from_slice(&u32::MAX.to_be_bytes());
        header[20..24].copy_from_slice(&u32::MAX.to_be_bytes());

        let error = validate_skin_png(&header).expect_err("oversized dimensions must be rejected");
        assert!(error.to_string().contains("64x64 or 64x32"));
    }

    #[test]
    fn rejects_malformed_skin_indexes() {
        let id = Uuid::new_v4().to_string();
        let first = LocalSkin {
            id: id.clone(),
            name: "First".into(),
            variant: SkinVariant::Classic,
            file_name: format!("{id}.png"),
            active: true,
        };
        let second_id = Uuid::new_v4().to_string();
        let second = LocalSkin {
            id: second_id.clone(),
            name: "Second".into(),
            variant: SkinVariant::Slim,
            file_name: format!("{second_id}.png"),
            active: true,
        };

        assert!(validate_skin_index(&[first.clone(), first.clone()]).is_err());
        assert!(validate_skin_index(&[first.clone(), second]).is_err());

        let invalid_name = LocalSkin {
            name: " ".into(),
            ..first.clone()
        };
        assert!(validate_skin_index(&[invalid_name]).is_err());

        let invalid_path = LocalSkin {
            file_name: "../skin.png".into(),
            ..first
        };
        assert!(validate_skin_index(&[invalid_path]).is_err());
    }

    #[tokio::test]
    async fn invalid_index_write_preserves_the_last_valid_library() {
        let _test_guard = TEST_LOCK.lock().await;
        let root = std::env::temp_dir().join(format!("novex-local-skin-index-{}", Uuid::new_v4()));
        oneclient_common::paths::set_launcher_dir(root.clone());

        let account = Uuid::new_v4();
        let id = Uuid::new_v4().to_string();
        let valid = LocalSkin {
            id: id.clone(),
            name: "Valid skin".into(),
            variant: SkinVariant::Classic,
            file_name: format!("{id}.png"),
            active: true,
        };
        write_index(account, &[valid.clone()])
            .await
            .expect("write initial valid index");

        let invalid = LocalSkin {
            file_name: "../escape.png".into(),
            ..valid.clone()
        };
        assert!(write_index(account, &[invalid]).await.is_err());

        let reloaded = read_index(account).await.expect("read preserved index");
        assert_eq!(reloaded, vec![valid]);
        let _ = std::fs::remove_dir_all(root);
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

    #[test]
    fn rejects_unsafe_skin_index_paths() {
        let id = Uuid::new_v4();
        let skin = LocalSkin {
            id: id.to_string(),
            name: "Unsafe".into(),
            variant: SkinVariant::Classic,
            file_name: "../outside.png".into(),
            active: true,
        };
        assert!(expected_skin_file_name(&skin).is_err());

        let safe = LocalSkin {
            file_name: format!("{id}.png"),
            ..skin
        };
        assert_eq!(expected_skin_file_name(&safe).unwrap(), format!("{id}.png"));
    }

    #[tokio::test]
    async fn loading_rejects_oversized_skin_files_before_reading() {
        let _test_guard = TEST_LOCK.lock().await;
        let root = std::env::temp_dir().join(format!("novex-local-skin-size-{}", Uuid::new_v4()));
        oneclient_common::paths::set_launcher_dir(root.clone());

        let account = Uuid::new_v4();
        let id = Uuid::new_v4().to_string();
        let directory = account_dir(account).unwrap();
        std::fs::create_dir_all(&directory).unwrap();
        let file_name = format!("{id}.png");
        std::fs::write(directory.join(&file_name), vec![0u8; MAX_SKIN_BYTES + 1]).unwrap();
        let skin = LocalSkin {
            id,
            name: "Oversized".into(),
            variant: SkinVariant::Classic,
            file_name,
            active: true,
        };

        let error = read_skin_file(account, &skin)
            .await
            .expect_err("oversized on-disk skin must be rejected");
        assert!(error.to_string().contains("2 MiB limit"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[tokio::test]
    async fn local_skin_library_round_trips_and_is_account_scoped() {
        let _test_guard = TEST_LOCK.lock().await;
        let root = std::env::temp_dir().join(format!("novex-local-skin-test-{}", Uuid::new_v4()));
        oneclient_common::paths::set_launcher_dir(root.clone());
        std::fs::create_dir_all(&root).expect("create isolated test directory");

        let source = root.join("source.png");
        std::fs::write(&source, png_with_dimensions(64, 64)).expect("write test skin");

        let account = Uuid::new_v4();
        let other_account = Uuid::new_v4();
        let classic = save_local_skin(account, &source, "Classic skin", SkinVariant::Classic)
            .await
            .expect("save first skin");
        let slim = save_local_skin(account, &source, "Slim skin", SkinVariant::Slim)
            .await
            .expect("save second skin");

        assert!(classic.active, "the first skin should become active");
        assert!(!slim.active, "later imports must not silently replace the active skin");
        assert!(list_local_skins(other_account).await.unwrap().is_empty());

        let (classic_bytes, classic_variant) = load_local_skin(account, &classic.id)
            .await
            .unwrap()
            .expect("individual skin should load by ID");
        assert_eq!(classic_variant, SkinVariant::Classic);
        assert!(validate_skin_png(&classic_bytes).is_ok());
        assert!(load_local_skin(other_account, &classic.id).await.unwrap().is_none());

        set_active_local_skin(account, &slim.id).await.unwrap();
        let (bytes, variant) = load_active_local_skin(account)
            .await
            .unwrap()
            .expect("active skin should load");
        assert_eq!(variant, SkinVariant::Slim);
        assert!(validate_skin_png(&bytes).is_ok());

        delete_local_skin(account, &classic.id).await.unwrap();
        let remaining = list_local_skins(account).await.unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, slim.id);
        assert!(remaining[0].active);

        delete_local_skin(account, &slim.id).await.unwrap();
        assert!(list_local_skins(account).await.unwrap().is_empty());
        assert!(load_active_local_skin(account).await.unwrap().is_none());

        let _ = std::fs::remove_dir_all(root);
    }
}
