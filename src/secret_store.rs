//! The GitHub token, in the system keyring. It is the one every Fond app shares
//! (`fond_github::token`): a sign-in in Kartoteka or Sputnik is a sign-in here, and
//! signing out here signs out of all of them. A token an older Zerkalo kept under its
//! own name is picked up on first use.

pub fn save_github_token(token: &str) -> Result<(), String> {
    fond_github::token::save(token).map_err(|e| e.to_string())
}

/// Keep a token found in an old config file, unless a newer sign-in or a sign-out has
/// already happened. `Ok` means the old copy can be thrown away.
pub fn adopt_github_token(token: &str) -> Result<(), String> {
    fond_github::token::adopt(token).map_err(|e| e.to_string())
}

pub fn load_github_token() -> Option<String> {
    fond_github::token::load().ok().flatten()
}

/// Signs out of GitHub in every Fond app.
pub fn delete_github_token() {
    let _ = fond_github::token::sign_out();
}

/// Reads the token without ever blocking the window: the keyring is asked on
/// a worker thread and `f` runs on the main loop with the answer. The Secret
/// Service can hang indefinitely on some systems, so nothing that runs on the
/// GTK main thread may call `load_github_token` directly.
pub fn with_token(f: impl FnOnce(Option<String>) + 'static) {
    gtk4::glib::spawn_future_local(async move {
        let token = gtk4::gio::spawn_blocking(load_github_token)
            .await
            .ok()
            .flatten();
        f(token);
    });
}

pub fn save_in_background(token: String) {
    std::thread::spawn(move || {
        let _ = save_github_token(&token);
    });
}

pub fn delete_in_background() {
    std::thread::spawn(delete_github_token);
}
