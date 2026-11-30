use super::*;

const HTTPS: &str = "https://config.example.com/config.json";
const CONFIG: &str =
    r#"{"chatHost":"chat.example.com:6337","connectionHosts":["production:connection.example.com:5555,443"]}"#;

/// A client folder and a state folder under the system's temporary folder, removed when dropped.
struct Folders {
    root: PathBuf,
    redirect: Redirect,
}

impl Folders {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("d3b-redirect-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let client = root.join("client");
        std::fs::create_dir_all(client.join("Dofus_Data").join("StreamingAssets"))
            .unwrap_or_else(|error| panic!("{error}"));
        let folders = Self {
            redirect: Redirect::new(&client, root.join("state")),
            root,
        };
        folders.launcher_writes(HTTPS);
        folders
    }

    /// Writes the `version` file as Ankama's launcher does, naming `url`.
    fn launcher_writes(&self, url: &str) {
        let bytes = format!("Version=3.7.13.17\r\nBuildDate=2026-11-03T14:09:52+00:00\r\nConfigUrl={url}\r\n");
        std::fs::write(&self.redirect.version, bytes).unwrap_or_else(|error| panic!("{error}"));
    }

    fn version(&self) -> String {
        std::fs::read_to_string(&self.redirect.version).unwrap_or_else(|error| panic!("{error}"))
    }

    fn state(&self, name: &str) -> Option<String> {
        std::fs::read_to_string(self.redirect.state.join(name)).ok()
    }

    fn apply(&self, downloaded: Option<&str>) -> Result<ConnectionHost, RelayError> {
        let original = self.redirect.original_url()?;
        self.redirect.apply(&original, downloaded)
    }

    fn applied(&self) -> bool {
        self.redirect.is_applied().unwrap_or_else(|error| panic!("{error}"))
    }
}

impl Drop for Folders {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn points_the_client_at_the_copy_and_keeps_the_state() {
    let folders = Folders::new("apply");

    let host = folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(host.host, "connection.example.com");
    assert_eq!(host.ports, vec![5555, 443]);
    assert_eq!(
        folders.version(),
        format!(
            "Version=3.7.13.17\r\nBuildDate=2026-11-03T14:09:52+00:00\r\nConfigUrl={}\r\n",
            folders.redirect.copy_url()
        )
    );
    assert_eq!(folders.state("config-url").as_deref(), Some(HTTPS));
    assert_eq!(folders.state("ankama-config.json").as_deref(), Some(CONFIG));
    let copy = folders.state("config.json").unwrap_or_default();
    assert!(copy.contains("production:127.0.13.59:5555,443"), "{copy}");
    assert!(folders.applied());
}

#[test]
fn after_a_crash_takes_the_kept_url() {
    let folders = Folders::new("crash");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));

    let original = folders
        .redirect
        .original_url()
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(original.url, HTTPS);
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    assert!(folders.applied());
    assert_eq!(folders.state("config-url").as_deref(), Some(HTTPS));
}

#[test]
fn restores_ankamas_file_byte_for_byte() {
    let folders = Folders::new("restore");
    let before = folders.version();
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));

    let restored = folders.redirect.restore().unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(restored, Restored::Restored);
    assert_eq!(folders.version(), before);
    assert!(!folders.applied());
}

#[test]
fn leaves_alone_a_line_that_is_no_longer_ours() {
    let folders = Folders::new("not-ours");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes("https://config.example.com/new.json");

    let restored = folders.redirect.restore().unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(restored, Restored::NotOurs);
    assert!(
        folders
            .version()
            .contains("ConfigUrl=https://config.example.com/new.json\r\n")
    );
}

#[test]
fn applies_again_after_the_launcher_rewrote_the_file() {
    let folders = Folders::new("again");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes("https://config.example.com/new.json");

    assert!(!folders.applied());
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));

    assert!(folders.applied());
    assert_eq!(
        folders.state("config-url").as_deref(),
        Some("https://config.example.com/new.json")
    );
}

#[test]
fn uses_the_kept_configuration_when_ankama_cannot_be_reached() {
    let folders = Folders::new("offline");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes(HTTPS);

    let host = folders.apply(None).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(host.host, "connection.example.com");
    assert!(folders.applied());
}

#[test]
fn touches_nothing_without_any_configuration() {
    let folders = Folders::new("nothing");
    let before = folders.version();

    let error = folders.apply(None).err();

    assert!(matches!(error, Some(RelayError::NoAnkamaConfig)), "{error:?}");
    assert_eq!(folders.version(), before);
    assert!(!folders.redirect.state.exists());
}

#[test]
fn touches_nothing_with_a_configuration_it_cannot_relay() {
    let folders = Folders::new("two-hosts");
    let before = folders.version();
    let two = r#"{"connectionHosts":["a:one.example.com:5555","b:two.example.com:5555"]}"#;

    let error = folders.apply(Some(two)).err();

    assert!(matches!(error, Some(RelayError::ConnectionHosts(2))), "{error:?}");
    assert_eq!(folders.version(), before);
    assert!(!folders.redirect.state.exists());
}

#[test]
fn refuses_another_programs_redirect() {
    let folders = Folders::new("elsewhere");
    folders.launcher_writes("file:///C:/Users/player/AppData/Local/D3B/client/config.json");

    let error = folders.redirect.original_url().err();

    assert!(matches!(error, Some(RelayError::RedirectedElsewhere)), "{error:?}");
}

#[test]
fn refuses_its_own_redirect_once_the_original_is_lost() {
    let folders = Folders::new("lost");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    std::fs::remove_file(folders.redirect.state.join("config-url")).unwrap_or_else(|error| panic!("{error}"));

    let error = folders.redirect.original_url().err();

    assert!(matches!(error, Some(RelayError::OriginalLost)), "{error:?}");
}

#[test]
fn refuses_a_version_file_rewritten_during_the_download() {
    let folders = Folders::new("changed");
    let original = folders
        .redirect
        .original_url()
        .unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes("https://config.example.com/new.json");

    let error = folders.redirect.apply(&original, Some(CONFIG)).err();

    assert!(matches!(error, Some(RelayError::VersionChanged)), "{error:?}");
    assert!(folders.version().contains("new.json"));
    assert!(!folders.redirect.state.exists());
}

#[test]
fn uses_the_kept_configuration_when_the_download_is_not_one() {
    let folders = Folders::new("proxy-page");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes(HTTPS);

    let host = folders.apply(Some("<html>sign in to the network</html>"));

    assert_eq!(
        host.map(|host| host.host).ok().as_deref(),
        Some("connection.example.com")
    );
    assert_eq!(folders.state("ankama-config.json").as_deref(), Some(CONFIG));
}

#[test]
fn refuses_a_new_configuration_it_cannot_relay_even_with_a_kept_one() {
    let folders = Folders::new("changed-config");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    folders.launcher_writes(HTTPS);
    let two = r#"{"connectionHosts":["a:one.example.com:5555","b:two.example.com:5555"]}"#;

    let error = folders.apply(Some(two)).err();

    assert!(matches!(error, Some(RelayError::ConnectionHosts(2))), "{error:?}");
    assert!(!folders.applied());
}

#[test]
fn restore_leaves_the_file_when_the_original_is_lost() {
    let folders = Folders::new("restore-lost");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    let redirected = folders.version();
    std::fs::remove_file(folders.redirect.state.join("config-url")).unwrap_or_else(|error| panic!("{error}"));

    let error = folders.redirect.restore().err();

    assert!(matches!(error, Some(RelayError::OriginalLost)), "{error:?}");
    assert_eq!(folders.version(), redirected);
}

#[test]
fn refuses_a_kept_url_that_is_not_ankamas() {
    let folders = Folders::new("kept-elsewhere");
    folders.apply(Some(CONFIG)).unwrap_or_else(|error| panic!("{error}"));
    std::fs::write(folders.redirect.state.join("config-url"), "file:///C:/elsewhere.json")
        .unwrap_or_else(|error| panic!("{error}"));

    let error = folders.redirect.original_url().err();

    assert!(matches!(error, Some(RelayError::OriginalLost)), "{error:?}");
}

#[test]
fn a_failed_rename_leaves_no_temporary_file() {
    let folders = Folders::new("rename");
    let target = folders.root.join("a-folder");
    std::fs::create_dir_all(target.join("inside")).unwrap_or_else(|error| panic!("{error}"));

    let error = write(&target, b"bytes").err();

    assert!(matches!(error, Some(RelayError::Io { .. })), "{error:?}");
    assert!(!folders.root.join("a-folder.d3b-tmp").exists());
}

#[test]
fn a_missing_version_file_names_its_path() {
    let folders = Folders::new("missing");
    std::fs::remove_file(&folders.redirect.version).unwrap_or_else(|error| panic!("{error}"));

    let error = folders.redirect.original_url().err();

    assert!(
        matches!(&error, Some(RelayError::Io { path, .. }) if path.ends_with("version")),
        "{error:?}"
    );
}

#[test]
fn refuses_a_version_file_too_large_without_reading_it_all() {
    let folders = Folders::new("large");
    std::fs::write(&folders.redirect.version, vec![b' '; 1 << 20]).unwrap_or_else(|error| panic!("{error}"));

    let error = folders.redirect.original_url().err();

    assert!(
        matches!(error, Some(RelayError::VersionTooLarge { size: 4097, .. })),
        "{error:?}"
    );
}

#[test]
fn file_urls_encode_spaces_and_accents() {
    assert_eq!(
        file_url(Path::new(r"C:\Users\Jérôme Dupont\config.json")),
        "file:///C:/Users/J%C3%A9r%C3%B4me%20Dupont/config.json"
    );
    assert_eq!(
        file_url(Path::new("/home/player/config.json")),
        "file:///home/player/config.json"
    );
}
