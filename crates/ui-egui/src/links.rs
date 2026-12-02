//! Project links used by the About dialog and the remaining Help commands. Photolight only
//! points at its own repository; the upstream ArtCraft community links are not carried over.

use serde_json::{Value, json};

use crate::PhotocraftApp;

pub const GITHUB: &str = "https://github.com/kinowill/Photolight";
pub const ISSUES: &str = "https://github.com/kinowill/Photolight/issues";

/// Help-menu link commands: (id, url). Labels live in `menus::UI_COMMANDS`.
pub const COMMANDS: &[(&str, &str)] = &[("help.github", GITHUB), ("help.reportIssue", ISSUES)];

pub fn url_for(id: &str) -> Option<&'static str> {
    COMMANDS.iter().find(|c| c.0 == id).map(|c| c.1)
}

/// Open `url` in the system browser (a new tab on the web) and note it in the status bar. Prefers
/// the platform `open_url` service (reliable on Windows/macOS/Linux); falls back to `ctx.open_url`.
pub fn open(app: &mut PhotocraftApp, ctx: &egui::Context, url: &str) -> Value {
    let opened = app.services.open_url.as_ref().map(|f| f(url).is_ok()).unwrap_or(false);
    if !opened {
        ctx.open_url(egui::OpenUrl::new_tab(url));
    }
    app.ui.status = format!("Opened {url}");
    json!({"url": url})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photolight_links_point_at_its_own_repository() {
        assert!(GITHUB.contains("kinowill/Photolight"));
        assert_eq!(url_for("help.github"), Some(GITHUB));
        assert_eq!(url_for("help.reportIssue"), Some(ISSUES));
        assert_eq!(url_for("help.discord"), None);
    }
}
