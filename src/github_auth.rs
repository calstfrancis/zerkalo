//! GitHub sign-in, through fond-core's `fond-github`: the one sign-in every Fond app
//! shares. Signing in here signs Kartoteka and Sputnik in too, and the other way round.
//! A token Zerkalo kept from its own OAuth app still works and is picked up on first use;
//! new sign-ins go through the shared Fond app.
//!
//! Everything here blocks: run it on a worker thread.

use std::sync::atomic::AtomicBool;

/// The name GitHub sees in each request's user agent.
const APP: &str = "Zerkalo";

pub use fond_github::DeviceCode as DeviceCodeResponse;
pub use fond_github::Error as GithubAuthError;
/// Who the signed-in user is, in the form git needs to record a commit, so setup never
/// has to ask for a name and email.
pub use fond_github::Identity;

/// Starts the device flow: a user code and link to show, plus a device code to poll with.
pub fn request_device_code() -> Result<DeviceCodeResponse, GithubAuthError> {
    fond_github::request_device_code(APP)
}

/// Blocks until the user approves (or denies, or the code expires), or `cancelled` is
/// set. Checks `cancelled` every second.
pub fn poll_for_access_token(
    device: &DeviceCodeResponse,
    cancelled: &AtomicBool,
) -> Result<String, GithubAuthError> {
    fond_github::poll_for_access_token(APP, device, cancelled)
}

/// Returns the login name of the authenticated user.
pub fn fetch_username(token: &str) -> Result<String, GithubAuthError> {
    fetch_identity(token).map(|i| i.login)
}

/// The signed-in account as a git identity: display name (or login) and the noreply
/// address GitHub attributes commits to.
pub fn fetch_identity(token: &str) -> Result<Identity, GithubAuthError> {
    fond_github::fetch_identity(APP, token)
}

/// Creates a new repository under the authenticated user's account and returns its
/// HTTPS clone URL.
pub fn create_repo(token: &str, name: &str, private: bool) -> Result<String, GithubAuthError> {
    fond_github::create_repo(APP, token, name, private)
}

/// Turns a folder name into a repository name GitHub will accept: it allows
/// only letters, digits, `.`, `-` and `_`, so a work folder called "My Thesis
/// (2026)" has to become something before it is sent, or repository creation
/// fails with a raw API error the user can do nothing with.
pub fn sanitize_repo_name(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.trim().chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(['-', '.'].as_slice());
    if trimmed.is_empty() {
        "zerkalo-docs".to_string()
    } else {
        trimmed.to_string()
    }
}

/// The repository name offered for a work folder — the folder's own name with
/// `-docs` after it, so the account's repository list says what the repository
/// holds rather than which program made it.
pub fn suggested_repo_name(work_dir: &std::path::Path) -> String {
    let stem = work_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("zerkalo");
    let base = sanitize_repo_name(stem);
    if base.ends_with("-docs") {
        base
    } else {
        format!("{base}-docs")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_names_drop_characters_github_rejects() {
        assert_eq!(sanitize_repo_name("My Thesis (2026)"), "my-thesis-2026");
        assert_eq!(sanitize_repo_name("Zerkalo"), "zerkalo");
        assert_eq!(sanitize_repo_name("a//b"), "a-b");
    }

    #[test]
    fn a_folder_name_made_entirely_of_rejected_characters_still_yields_a_name() {
        assert_eq!(sanitize_repo_name("!!!"), "zerkalo-docs");
        assert_eq!(sanitize_repo_name(""), "zerkalo-docs");
    }

    #[test]
    fn the_default_work_folder_suggests_zerkalo_docs() {
        assert_eq!(
            suggested_repo_name(std::path::Path::new("/home/x/Documents/Zerkalo")),
            "zerkalo-docs"
        );
    }

    #[test]
    fn a_named_project_folder_keeps_its_name() {
        assert_eq!(
            suggested_repo_name(std::path::Path::new("/home/x/Documents/My Thesis")),
            "my-thesis-docs"
        );
    }

    #[test]
    fn a_folder_already_ending_in_docs_is_not_given_a_second_suffix() {
        assert_eq!(
            suggested_repo_name(std::path::Path::new("/home/x/thesis-docs")),
            "thesis-docs"
        );
    }
}
