//! Steam Family in the store window. Each step runs once. Only the family
//! management page can supply the account or run a same-origin GET.

use connectors::steam::FamilyLibrary;
use connectors::steam::family::{
    FAMILY_PAGE, StorePage, group_request, library_request, parse_group, parse_shared_apps,
    store_page,
};
use domain::FamilyGroup;
use serde::Deserialize;
use tao::event_loop::EventLoopProxy;
use wry::WebView;

use super::{Message, WindowOutcome, send};

const ACCOUNT: &str = r#"JSON.parse(document.getElementById('application_config')?.getAttribute('data-userinfo'))?.steamid"#;
const FETCH: &str = include_str!("steam.js");
const GROUP_READY: &str = "glm-family-group-ready";
const LIBRARY_READY: &str = "glm-family-library-ready";

#[derive(PartialEq, Eq)]
pub(super) enum Step {
    Waiting,
    Account,
    Group,
    Library(u64),
}

#[derive(Deserialize)]
struct Reply {
    status: u16,
    result: Option<String>,
    body: String,
}

fn body(result: &str) -> Result<String, WindowOutcome> {
    let reply: Reply = serde_json::from_str(result).map_err(|_| WindowOutcome::Unreadable)?;
    match (reply.status, reply.result.as_deref()) {
        (200, Some("1")) => Ok(reply.body),
        (401 | 403, _) | (200, Some("15" | "21")) => Err(WindowOutcome::Refused),
        _ => Err(WindowOutcome::Unreadable),
    }
}

fn verify_account(result: &str, expected: u64) -> Result<(), WindowOutcome> {
    let account: String = serde_json::from_str(result).map_err(|_| WindowOutcome::Unreadable)?;
    let id = account
        .parse::<u64>()
        .ok()
        .filter(|&id| id != 0)
        .ok_or(WindowOutcome::Unreadable)?;
    if id != expected {
        return Err(WindowOutcome::OtherAccount {
            steam_id: id.to_string(),
        });
    }
    Ok(())
}

/// Check the current address as well as the load event. A navigation can
/// start between the event, the call to wry and execution in the page.
fn script(view: &WebView, expression: &str) -> Result<String, WindowOutcome> {
    if view.url().ok().and_then(|url| store_page(&url)) != Some(StorePage::Family) {
        return Err(WindowOutcome::Unreadable);
    }
    Ok(format!(
        "location.origin + location.pathname === '{FAMILY_PAGE}' ? ({expression}) : null"
    ))
}

fn evaluate(
    view: &WebView,
    proxy: &EventLoopProxy<Message>,
    expression: &str,
) -> Result<(), WindowOutcome> {
    let proxy = proxy.clone();
    view.evaluate_script_with_callback(&script(view, expression)?, move |value| {
        send(&proxy, Message::Body(value));
    })
    .map_err(|_| WindowOutcome::Unreadable)
}

fn fetch(view: &WebView, url: String, ready: &str) -> Result<(), WindowOutcome> {
    // Rust constructs both URLs from integers. No page supplies a URL.
    let url = serde_json::to_string(&url).map_err(|_| WindowOutcome::Unreadable)?;
    let call = format!("({FETCH})({url}, '{ready}')");
    view.evaluate_script(&script(view, &call)?)
        .map_err(|_| WindowOutcome::Unreadable)
}

impl Step {
    pub(super) fn start(
        &mut self,
        view: &WebView,
        proxy: &EventLoopProxy<Message>,
    ) -> Result<(), WindowOutcome> {
        *self = Self::Account;
        evaluate(view, proxy, ACCOUNT)
    }

    pub(super) fn ready(
        &self,
        view: &WebView,
        proxy: &EventLoopProxy<Message>,
        title: &str,
    ) -> Result<(), WindowOutcome> {
        if matches!(
            (self, title),
            (Self::Group, GROUP_READY) | (Self::Library(_), LIBRARY_READY)
        ) {
            evaluate(view, proxy, "window.glmFamilyReply")
        } else {
            Ok(())
        }
    }

    pub(super) fn advance(
        &mut self,
        view: &WebView,
        steam_id: u64,
        result: &str,
    ) -> Result<Option<FamilyLibrary>, WindowOutcome> {
        let (group, apps) = match self {
            Self::Waiting => return Err(WindowOutcome::Unreadable),
            Self::Account => {
                verify_account(result, steam_id)?;
                *self = Self::Group;
                fetch(view, group_request(steam_id), GROUP_READY)?;
                return Ok(None);
            }
            Self::Group => {
                if let Some(id) =
                    parse_group(&body(result)?).map_err(|_| WindowOutcome::Unreadable)?
                {
                    *self = Self::Library(id);
                    fetch(view, library_request(steam_id, id), LIBRARY_READY)?;
                    return Ok(None);
                }
                (FamilyGroup::NotMember, vec![])
            }
            Self::Library(id) => {
                let apps = parse_shared_apps(&body(result)?, steam_id)
                    .map_err(|_| WindowOutcome::Unreadable)?;
                (FamilyGroup::Member(id.to_string()), apps)
            }
        };
        Ok(Some(FamilyLibrary {
            steam_id: steam_id.to_string(),
            group,
            apps,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_matching_account_as_text_can_start_a_read() {
        let user = 76561197960287930;
        assert_eq!(verify_account(r#""76561197960287930""#, user), Ok(()));
        assert!(matches!(
            verify_account(r#""76561197960287931""#, user),
            Err(WindowOutcome::OtherAccount { .. })
        ));
        // A JavaScript number might have lost digits.
        for value in ["76561197960287930", "null", "", r#""0""#, r#""unknown""#] {
            assert_eq!(verify_account(value, user), Err(WindowOutcome::Unreadable));
        }
    }

    #[test]
    fn both_http_and_steam_must_report_success() {
        assert_eq!(
            body(r#"{"status":200,"result":"1","body":"EAE="}"#).unwrap(),
            "EAE="
        );
        for value in [
            r#"{"status":200,"result":"8","body":""}"#,
            r#"{"status":200,"result":null,"body":"EAE="}"#,
            r#"{"status":503,"result":"1","body":"EAE="}"#,
            "null",
            "",
        ] {
            assert_eq!(body(value), Err(WindowOutcome::Unreadable));
        }
        assert_eq!(
            body(r#"{"status":200,"result":"15","body":""}"#),
            Err(WindowOutcome::Refused)
        );
        assert_eq!(
            body(r#"{"status":401,"result":null,"body":""}"#),
            Err(WindowOutcome::Refused)
        );
    }
}
