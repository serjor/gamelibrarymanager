//! Steam Family uses the store session in the login window. Only the public
//! profile names use the Web API key.
//!
//! Checked on 2026-12-30. The old pointssummary/ajaxgetasyncconfig returned
//! HTML without webapi_token even with a session. The family management page
//! redirects to /login/ without a session. Both GETs below returned HTTP 200
//! and X-eresult 8 without a session. Both returned HTTP 200, X-eresult 1
//! and binary protobuf with a session. Check both codes before decoding.
//! For two borrowed games, rt_last_played (seconds since the epoch) and
//! rt_playtime (minutes) matched the connected player's Steam client.
//!
//! References: Revadike/InternalSteamWebAPI, "Unified Messages", and
//! SteamTracking/Protobufs, webui/service_familygroups.proto. Only the fields
//! we need are listed here. In particular, a group ID is a varint in the
//! first answer and a fixed64 in the next request.

use std::collections::HashMap;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use domain::{ConnectorError, FamilyApp, FamilyGroup, FamilyOwner, StoreSession};
use prost::Message;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::SteamConnector;

pub const FAMILY_PAGE: &str = "https://store.steampowered.com/account/familymanagement/";
const STORE: &str = "https://store.steampowered.com";
const SUMMARIES_BATCH: usize = 100;

/// The only data that the family window passes to the application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyLibrary {
    pub steam_id: String,
    pub group: FamilyGroup,
    pub apps: Vec<FamilyApp>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorePage {
    Family,
    SignIn,
    Home,
}

/// A redirect can go to the sign in, or back to the store home after it.
pub fn store_page(address: &str) -> Option<StorePage> {
    let url = reqwest::Url::parse(address).ok()?;
    if url.origin().ascii_serialization() != STORE {
        return None;
    }
    match url.path() {
        "/account/familymanagement/" => Some(StorePage::Family),
        "/login/" | "/login" => Some(StorePage::SignIn),
        "/" => Some(StorePage::Home),
        _ => None,
    }
}

#[derive(Message)]
struct GroupRequest {
    #[prost(uint64, tag = "1")]
    steam_id: u64,
}

#[derive(Message)]
struct GroupResponse {
    #[prost(uint64, tag = "1")]
    group_id: u64,
    #[prost(bool, tag = "2")]
    not_member: bool,
}

#[derive(Message)]
struct LibraryRequest {
    #[prost(fixed64, tag = "1")]
    group_id: u64,
    // include_own, include_excluded and include_non_games default to false.
    #[prost(string, tag = "5")]
    language: String,
    #[prost(fixed64, tag = "8")]
    steam_id: u64,
}

#[derive(Message)]
struct LibraryResponse {
    #[prost(message, repeated, tag = "1")]
    apps: Vec<SharedApp>,
    #[prost(fixed64, optional, tag = "2")]
    owner_steamid: Option<u64>,
}

#[derive(Message)]
struct SharedApp {
    #[prost(uint32, tag = "1")]
    app_id: u32,
    #[prost(fixed64, repeated, packed = "false", tag = "2")]
    owners: Vec<u64>,
    #[prost(string, tag = "6")]
    name: String,
    #[prost(int32, tag = "10")]
    exclude_reason: i32,
    #[prost(uint32, tag = "12")]
    rt_last_played: u32,
    #[prost(uint32, optional, tag = "13")]
    rt_playtime: Option<u32>,
    #[prost(int32, optional, tag = "14")]
    app_type: Option<i32>,
}

fn request(method: &str, message: impl Message) -> String {
    let mut url = reqwest::Url::parse(STORE).expect("fixed Steam origin");
    url.set_path(&format!("/um/FamilyGroups/{method}/"));
    url.query_pairs_mut().append_pair(
        "input_protobuf_encoded",
        &STANDARD.encode(message.encode_to_vec()),
    );
    url.into()
}

pub fn group_request(steam_id: u64) -> String {
    request("GetFamilyGroupForUser", GroupRequest { steam_id })
}

pub fn library_request(steam_id: u64, group_id: u64) -> String {
    request(
        "GetSharedLibraryApps",
        LibraryRequest {
            group_id,
            steam_id,
            language: "english".to_owned(),
        },
    )
}

/// A missing or contradictory answer must not clear the last good list.
/// Only an explicit non-member flag means that there is no family.
pub fn parse_group(body: &str) -> Result<Option<u64>, ConnectorError> {
    let group: GroupResponse = decode(body)?;
    match (group.group_id, group.not_member) {
        (0, true) => Ok(None),
        (id, false) if id != 0 => Ok(Some(id)),
        _ => Err(invalid_response()),
    }
}

fn invalid_response() -> ConnectorError {
    ConnectorError::Unexpected("invalid Steam family response".to_owned())
}

fn decode<T: Message + Default>(body: &str) -> Result<T, ConnectorError> {
    let bytes = STANDARD.decode(body).map_err(|_| invalid_response())?;
    T::decode(bytes.as_slice()).map_err(|_| invalid_response())
}

/// A successful library with no games can still identify its owner.
pub fn parse_shared_apps(body: &str, steam_id: u64) -> Result<Vec<FamilyApp>, ConnectorError> {
    let library: LibraryResponse = decode(body)?;
    if library.owner_steamid.is_some_and(|id| id != steam_id)
        || (library.apps.is_empty() && library.owner_steamid.is_none())
    {
        return Err(invalid_response());
    }
    let mut apps = Vec::new();
    for app in library.apps {
        if app.exclude_reason != 0 || app.app_type.unwrap_or(1) != 1 {
            continue;
        }
        if app.app_id == 0 || app.owners.is_empty() || app.owners.contains(&0) {
            return Err(invalid_response());
        }
        let owners: Vec<_> = app
            .owners
            .into_iter()
            .filter(|&id| id != steam_id)
            .map(|id| FamilyOwner {
                steam_id: id.to_string(),
                name: None,
            })
            .collect();
        if owners.is_empty() {
            continue;
        }
        let title = match app.name.trim() {
            "" => format!("Steam {}", app.app_id),
            name => name.to_owned(),
        };
        apps.push(FamilyApp {
            app_id: app.app_id.to_string(),
            title,
            owners,
            last_played_at: (app.rt_last_played != 0).then_some(i64::from(app.rt_last_played)),
            playtime_minutes: app.rt_playtime.map(i64::from),
            igdb_id: None,
        });
    }
    Ok(apps)
}

impl SteamConnector {
    /// The names of the profiles, with the API key of the user. This endpoint
    /// does accept the key, and the names of the profiles are public.
    pub async fn player_names(
        &self,
        session: &StoreSession,
        steam_ids: &[String],
    ) -> Result<HashMap<String, String>, ConnectorError> {
        let credential = Self::credential(session)?;
        let url = format!("{}/ISteamUser/GetPlayerSummaries/v2/", self.api_base);
        let mut names = HashMap::with_capacity(steam_ids.len());
        for batch in steam_ids.chunks(SUMMARIES_BATCH) {
            let ids = batch.join(",");
            let body = self
                .get(
                    &url,
                    &[
                        ("key", credential.api_key.as_str()),
                        ("steamids", ids.as_str()),
                    ],
                )
                .await?;
            names.extend(parse_player_names(&body)?);
        }
        Ok(names)
    }
}

/// The names of `GetPlayerSummaries`, by steamid.
pub fn parse_player_names(body: &str) -> Result<HashMap<String, String>, ConnectorError> {
    let response = response(body)?;
    let players = response
        .get("players")
        .and_then(Value::as_array)
        .ok_or_else(|| ConnectorError::Unexpected("response.players is absent".to_owned()))?;
    Ok(players
        .iter()
        .filter_map(|player| {
            let steam_id = player.get("steamid").and_then(id_text)?;
            let name = player.get("personaname").and_then(Value::as_str)?;
            Some((steam_id, name.to_owned()))
        })
        .collect())
}

fn response(body: &str) -> Result<Value, ConnectorError> {
    let mut value: Value = serde_json::from_str(body)
        .map_err(|e| ConnectorError::Unexpected(format!("unreadable answer: {e}")))?;
    value
        .get_mut("response")
        .map(Value::take)
        .ok_or_else(|| ConnectorError::Unexpected("the answer has no response".to_owned()))
}

/// A 64-bit identifier as text, from text or from an integer. A float is not
/// an identifier: it has already lost the last digits.
fn id_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()) => {
            Some(text.clone())
        }
        Value::Number(number) => number.as_u64().map(|n| n.to_string()),
        _ => None,
    }
}
