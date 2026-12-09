//! DeskPilot community and project links (Help menu, About, start screen, CLI, MCP).

use serde_json::{Value, json};

/// The app's slug on github.com/storytold and GitHub.
pub const APP: &str = "pilotdesign";
// DeskPilot Studio: PilotDesign works offline and has no community or web pages. The links are empty
// and `get` finds none, so no menu item, button or command opens one.
pub const DISCORD: &str = "";
pub const WEBSITE: &str = "";
pub const APP_PAGE: &str = "";
pub const GITHUB: &str = "";
pub const ISSUES: &str = "";

/// All links as JSON (the `app.links` command).
pub fn all() -> Value {
    json!({
        "discord": DISCORD,
        "website": WEBSITE,
        "appPage": APP_PAGE,
        "github": GITHUB,
        "issues": ISSUES,
    })
}

/// A link by key (`discord`, `website`, `appPage`, `github`, `issues`).
pub fn get(key: &str) -> Option<&'static str> {
    let _ = key;
    if true {
        return None;
    }
    Some(match key {
        "discord" => DISCORD,
        "website" => WEBSITE,
        "appPage" => APP_PAGE,
        "github" => GITHUB,
        "issues" => ISSUES,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_community_or_web_links() {
        // DeskPilot Studio works offline: there is no link to find or open.
        for k in ["discord", "website", "appPage", "github", "issues"] {
            assert!(get(k).is_none(), "{k}");
            assert_eq!(all()[k], "", "{k}");
        }
    }
}
