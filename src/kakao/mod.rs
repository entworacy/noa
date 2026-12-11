mod catalog;
mod seal;

use std::{
    fs,
    path::{Path, PathBuf},
};

pub use catalog::{CustomMessageDraft, DeliveryState, OwnedProfile, OwnedProfileKind, RoomCatalog};

pub(crate) fn database_dir(app_path: &Path) -> Option<PathBuf> {
    let databases = app_path.join("databases");
    let account_dirs = fs::read_dir(&databases)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path());
    std::iter::once(databases)
        .chain(account_dirs)
        .filter_map(|dir| {
            let db = fs::metadata(dir.join("KakaoTalk.db")).ok()?;
            if !db.is_file() {
                return None;
            }
            let wal_mtime = fs::metadata(dir.join("KakaoTalk.db-wal"))
                .and_then(|wal| wal.modified())
                .ok();
            Some((db.modified().ok().max(wal_mtime), dir))
        })
        .max()
        .map(|(_, dir)| dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn finds_legacy_and_account_databases_and_uses_latest_wal() {
        let app = tempfile::tempdir().unwrap();
        let legacy = app.path().join("databases");
        let account = legacy.join("account");
        fs::create_dir_all(&account).unwrap();
        assert_eq!(database_dir(app.path()), None);

        let now = SystemTime::now();
        let write_at = |path, modified| {
            fs::File::create(path)
                .unwrap()
                .set_modified(modified)
                .unwrap();
        };
        write_at(legacy.join("KakaoTalk.db"), now);
        write_at(account.join("KakaoTalk.db"), now - Duration::from_secs(60));
        assert_eq!(database_dir(app.path()), Some(legacy));

        write_at(
            account.join("KakaoTalk.db-wal"),
            now + Duration::from_secs(60),
        );
        assert_eq!(database_dir(app.path()), Some(account));
    }
}
