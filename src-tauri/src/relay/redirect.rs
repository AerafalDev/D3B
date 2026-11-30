pub(super) mod ankama_config;
mod version_file;

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::{ADDRESS, RelayError};
use ankama_config::{AnkamaConfig, ConnectionHost};
use version_file::VersionFile;

/// The client's redirect to the relay, for the app's life (`docs/relay.md`, "The redirect"; inferred,
/// `main:docs/client.md`, D35, measured on 3.7.12.12 and 3.7.13.17 by the owner).
///
/// The client's `version` file names Ankama's configuration; while redirected, it names D3B's copy, a `file:` URL,
/// whose connection host is the relay. The state, outside the client and outside D3B's install folder:
/// `config-url` (Ankama's URL), `ankama-config.json` (the last configuration downloaded, used when Ankama cannot be
/// reached) and `config.json` (the copy the client reads).
#[derive(Debug, Clone)]
pub(crate) struct Redirect {
    version: PathBuf,
    state: PathBuf,
}

/// What [`Redirect::original_url`] found in the `version` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Original {
    /// Ankama's configuration URL, to download.
    pub(crate) url: String,
}

/// What [`Redirect::restore`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Restored {
    /// Ankama's URL is back in the `version` file.
    Restored,
    /// The line was no longer D3B's (the launcher rewrote it, or it was never redirected): left alone.
    NotOurs,
}

impl Redirect {
    const ORIGINAL: &'static str = "config-url";
    const ANKAMA: &'static str = "ankama-config.json";
    const COPY: &'static str = "config.json";

    /// The redirect of the client installed in `client` (its folder holding `Dofus_Data`), its state in `state`.
    pub(crate) fn new(client: &Path, state: PathBuf) -> Self {
        Self {
            version: client.join("Dofus_Data").join("StreamingAssets").join("version"),
            state,
        }
    }

    /// The `file:` URL of D3B's copy, which the `version` file names while redirected.
    pub(crate) fn copy_url(&self) -> String {
        file_url(&self.state.join(Self::COPY))
    }

    /// Ankama's configuration URL: the `version` file's when it is an `https:` URL, the kept one when the line is
    /// already D3B's (after a crash). Any other URL is another program's redirect (or the C# D3B's): refused, since
    /// putting it back at quit would leave the client on a configuration nobody serves.
    pub(crate) fn original_url(&self) -> Result<Original, RelayError> {
        let url = self.read_version()?.config_url().to_owned();
        if url == self.copy_url() {
            let kept = self.state.join(Self::ORIGINAL);
            return match std::fs::read_to_string(&kept) {
                Ok(url) if url.starts_with("https:") => Ok(Original { url }),
                Ok(_) => Err(RelayError::OriginalLost),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(RelayError::OriginalLost),
                Err(source) => Err(RelayError::Io { path: kept, source }),
            };
        }
        if !url.starts_with("https:") {
            return Err(RelayError::RedirectedElsewhere);
        }
        Ok(Original { url })
    }

    /// Redirects the client: writes the state, then points `version` at D3B's copy. `downloaded` is Ankama's
    /// configuration just read from `original`, or `None` when it could not be reached; the kept one is used then, and
    /// also when what came is not a configuration at all (a proxy's page). A configuration D3B cannot relay is
    /// refused, never replaced by the kept one: Ankama changed it. Nothing is touched when no configuration can be
    /// read. Returns Ankama's connection host, the one the relay connects to.
    pub(crate) fn apply(&self, original: &Original, downloaded: Option<&str>) -> Result<ConnectionHost, RelayError> {
        let (config, fresh) = match downloaded.map(|text| (text, AnkamaConfig::parse(text))) {
            Some((text, Ok(config))) => (config, Some(text)),
            Some((_, Err(RelayError::ConfigNotJson(_) | RelayError::ConfigTooLarge { .. }))) | None => {
                (self.kept_config()?, None)
            }
            Some((_, Err(error))) => return Err(error),
        };

        // The launcher may have rewritten the file while the configuration downloaded.
        self.check_unchanged(original)?;
        std::fs::create_dir_all(&self.state).map_err(|source| RelayError::Io {
            path: self.state.clone(),
            source,
        })?;
        write(&self.state.join(Self::ORIGINAL), original.url.as_bytes())?;
        if let Some(text) = fresh {
            write(&self.state.join(Self::ANKAMA), text.as_bytes())?;
        }
        write(&self.state.join(Self::COPY), config.redirected_to(ADDRESS).as_bytes())?;

        // Read last, just before writing, so that an update the launcher wrote meanwhile is not undone.
        let version = self.check_unchanged(original)?;
        let ours = self.copy_url();
        if version.config_url() != ours {
            write(&self.version, &version.with_config_url(&ours))?;
        }
        Ok(config.connection_host().clone())
    }

    /// The `version` file, when it still names `original` or D3B's copy.
    fn check_unchanged(&self, original: &Original) -> Result<VersionFile, RelayError> {
        let version = self.read_version()?;
        if version.config_url() != original.url && version.config_url() != self.copy_url() {
            return Err(RelayError::VersionChanged);
        }
        Ok(version)
    }

    fn kept_config(&self) -> Result<AnkamaConfig, RelayError> {
        let kept = self.state.join(Self::ANKAMA);
        match std::fs::read_to_string(&kept) {
            Ok(text) => AnkamaConfig::parse(&text),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(RelayError::NoAnkamaConfig),
            Err(source) => Err(RelayError::Io { path: kept, source }),
        }
    }

    /// The client's build, from its `version` file; `None` when it cannot be read.
    pub(crate) fn client_build(&self) -> Option<String> {
        self.read_version().ok()?.build().map(str::to_owned)
    }

    /// Whether the `version` file still names D3B's copy; `false` once the launcher rewrote it (an update or a
    /// repair, both measured by the owner on 3.7.13.17, 2026-11-11), which calls for applying again.
    pub(crate) fn is_applied(&self) -> Result<bool, RelayError> {
        Ok(self.read_version()?.config_url() == self.copy_url())
    }

    /// Puts Ankama's URL back, only if the line is still D3B's.
    pub(crate) fn restore(&self) -> Result<Restored, RelayError> {
        let version = self.read_version()?;
        if version.config_url() != self.copy_url() {
            return Ok(Restored::NotOurs);
        }
        let original = self.original_url()?;
        write(&self.version, &version.with_config_url(&original.url))?;
        Ok(Restored::Restored)
    }

    fn read_version(&self) -> Result<VersionFile, RelayError> {
        use std::io::Read;

        let io = |source| RelayError::Io {
            path: self.version.clone(),
            source,
        };
        // One byte past the limit is enough for the parser to refuse a file that is too large.
        let mut bytes = Vec::new();
        std::fs::File::open(&self.version)
            .map_err(io)?
            .take(VersionFile::LIMIT as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(io)?;
        VersionFile::parse(bytes)
    }
}

/// Downloads Ankama's configuration, at most [`AnkamaConfig::LIMIT`] bytes; `None` when it cannot be reached, so
/// that the kept copy is used. Network only: not unit tested, measured in game (`docs/relay.md`).
pub(crate) async fn download(url: &str) -> Option<String> {
    const TIMEOUT: Duration = Duration::from_secs(10);

    // reqwest is built on rustls without a crypto provider, as the updater's is; install ring's, as the updater does.
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    let client = reqwest::Client::builder().timeout(TIMEOUT).build().ok()?;
    let mut response = client.get(url).send().await.ok()?.error_for_status().ok()?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        body.extend_from_slice(&chunk);
        if body.len() > AnkamaConfig::LIMIT {
            return None;
        }
    }
    String::from_utf8(body).ok()
}

/// Writes `bytes` to a temporary file beside `path`, then renames it over `path`, so that a client starting meanwhile
/// never reads half a file.
fn write(path: &Path, bytes: &[u8]) -> Result<(), RelayError> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".d3b-tmp");
    let temporary = PathBuf::from(temporary);
    let io = |source| RelayError::Io {
        path: path.to_path_buf(),
        source,
    };
    std::fs::write(&temporary, bytes).map_err(io)?;
    std::fs::rename(&temporary, path).map_err(|error| {
        // A temporary file left beside the client's `version` is one more file in Ankama's folder for its repair to
        // flag; the rename fails on Windows while another process holds the target.
        let _ = std::fs::remove_file(&temporary);
        io(error)
    })
}

/// The `file:` URL of an absolute path: forward slashes, every byte but letters, digits and `-._~/:` percent-encoded,
/// as .NET's `Uri.AbsoluteUri` writes it. Ours, not measured: whether the client reads a path with a space or an accent
/// is on the relay's checklist (`docs/relay.md`).
fn file_url(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from(if text.starts_with('/') { "file://" } else { "file:///" });
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~/:".contains(&byte) {
            url.push(char::from(byte));
        } else {
            // Writing to a `String` cannot fail.
            let _ = write!(url, "%{byte:02X}");
        }
    }
    url
}

#[cfg(test)]
mod tests;
