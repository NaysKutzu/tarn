//! Last signed-in account (name, photo, handle) on disk, so a relaunch can
//! show it immediately instead of "Sign in" while the session is restored.
//! No cookies or tokens here - those stay in the keyring / encrypted file.

use std::path::Path;

use crate::models::AccountInfo;

const FILE: &str = "account.json";

pub fn load(dir: &Path) -> Option<AccountInfo> {
    let bytes = std::fs::read(dir.join(FILE)).ok()?;
    let a: AccountInfo = serde_json::from_slice(&bytes).ok()?;
    (!a.name.trim().is_empty()).then_some(a)
}

/// Write (or remove, for `None`) the cached account.
pub fn store(dir: &Path, account: Option<&AccountInfo>) {
    let path = dir.join(FILE);
    match account {
        Some(a) => {
            // page_id selects a brand channel for requests; only the live
            // account check may set that, so don't persist it here.
            let a = AccountInfo { page_id: None, ..a.clone() };
            if let Ok(bytes) = serde_json::to_vec(&a) {
                let tmp = path.with_extension("tmp");
                if std::fs::write(&tmp, bytes).is_ok() {
                    let _ = std::fs::rename(&tmp, &path);
                }
            }
        }
        None => {
            let _ = std::fs::remove_file(&path);
        }
    }
}
