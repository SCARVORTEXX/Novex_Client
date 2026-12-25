use std::time::Duration;

use bytes::Bytes;
use freya::prelude::*;
use freya::query::{QueriesStorage, Query, QueryCapability, UseQuery, use_query};
use oneclient_core::LauncherError;
use uuid::Uuid;

use crate::AppAssets;

const LOCAL_SKIN_STALE: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct LocalSkinQuery;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct LocalSkinKeys {
    uuid: String,
}

impl QueryCapability for LocalSkinQuery {
    type Ok = Option<(Bytes, bool)>;
    type Err = LauncherError;
    type Keys = LocalSkinKeys;

    async fn run(&self, keys: &Self::Keys) -> Result<Self::Ok, Self::Err> {
        let Ok(uuid) = Uuid::parse_str(&keys.uuid) else {
            return Ok(None);
        };
        let skin = oneclient_mc::load_active_local_skin(uuid).await?;
        Ok(skin.map(|(bytes, variant)| {
            (Bytes::from(bytes), variant == oneclient_mc::SkinVariant::Slim)
        }))
    }
}

pub fn use_local_player_skin(uuid: String) -> UseQuery<LocalSkinQuery> {
    use_query(
        Query::new(LocalSkinKeys { uuid }, LocalSkinQuery)
            .stale_time(LOCAL_SKIN_STALE),
    )
}

pub fn use_player_skin(uuid: String) -> (Bytes, bool) {
    let local = use_local_player_skin(uuid.clone());
    if let Some(Some((bytes, slim))) = crate::hooks::settled_or_loading(&local) {
        return (bytes, slim);
    }

    let profile = super::use_player_profile(uuid.clone(), None::<String>);

    let (skin_url, is_slim) = crate::hooks::settled_or_loading(&profile)
        .map_or((None, false), |profile| (profile.skin_url, profile.is_slim));

    let skin_query = super::use_cached_image(skin_url.clone(), 256);

    let steve = use_memo(|| AppAssets::get_bytes("steve.png").unwrap_or_default());
    let alex = use_memo(|| AppAssets::get_bytes("alex.png").unwrap_or_default());

    let default_slim = (java_string_hash(&uuid) & 1) == 1;

    match crate::hooks::loaded_image(skin_url.as_deref(), &skin_query) {
        Some((_, bytes)) => (bytes, is_slim),
        None if default_slim => (alex.read().clone(), true),
        None => (steve.read().clone(), false),
    }
}

fn java_string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for c in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(c as i32);
    }
    h
}


pub async fn invalidate_local_skin_query() {
    QueriesStorage::<LocalSkinQuery>::invalidate_all().await;
}
