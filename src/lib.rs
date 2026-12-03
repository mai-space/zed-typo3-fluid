//! Zed-Extension-Glue für TYPO3 Fluid.
//!
//! Startet den dependency-freien Node-Language-Server (`server/server.js` +
//! `viewhelpers.json`) über Zeds Node. Für Dev-Extensions wird der lokale
//! `server/`-Ordner genutzt. Sobald eigene GitHub-Releases existieren, greift
//! der Download-Pfad (siehe `GITHUB_REPO` / `ASSET_NAME`).
//!
//! User-Settings unter `lsp."fluid-language-server".settings` werden an den
//! Server weitergereicht.

use zed_extension_api::{
    self as zed, serde_json::Value, settings::LspSettings, Command, DownloadedFileType,
    GithubReleaseOptions, LanguageServerId, LanguageServerInstallationStatus, Result, Worktree,
};

const SERVER_NAME: &str = "fluid-language-server";
/// Relativer Pfad zum gebündelten Server (Dev-Extension / Repo-Checkout).
const LOCAL_SERVER_PATH: &str = "server/server.js";
/// GitHub `owner/repo` für Release-Downloads (Fallback, wenn kein lokaler
/// `server/` vorhanden ist). Dev-Extensions nutzen weiterhin den lokalen Pfad.
const GITHUB_REPO: Option<&str> = Some("mai-space/zed-typo3-fluid");
const ASSET_NAME: &str = "fluid-language-server.tar.gz";

struct FluidExtension {
    cached_server_path: Option<String>,
}

impl FluidExtension {
    /// Liefert einen relativen Pfad zu `server.js` (cwd = Extension-Workdir).
    fn server_script_path(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        if let Some(path) = &self.cached_server_path {
            if std::fs::metadata(path).is_ok_and(|m| m.is_file()) {
                return Ok(path.clone());
            }
        }

        // 1) Lokaler Server (Dev Extension / Checkout)
        if std::fs::metadata(LOCAL_SERVER_PATH).is_ok_and(|m| m.is_file()) {
            self.cached_server_path = Some(LOCAL_SERVER_PATH.to_string());
            return Ok(LOCAL_SERVER_PATH.to_string());
        }

        // 2) Optional: Download aus eigenem GitHub-Release
        let Some(repo) = GITHUB_REPO else {
            return Err(format!(
                "Fluid language server not found at `{LOCAL_SERVER_PATH}` and no GITHUB_REPO configured for downloads"
            ));
        };

        zed::set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = zed::latest_github_release(
            repo,
            GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let asset = release
            .assets
            .iter()
            .find(|a| a.name == ASSET_NAME)
            .ok_or_else(|| format!("release {} has no asset {ASSET_NAME}", release.version))?;

        let version_dir = format!("{SERVER_NAME}-{}", release.version);
        let server_path = format!("{version_dir}/server.js");

        if !std::fs::metadata(&server_path).is_ok_and(|m| m.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &LanguageServerInstallationStatus::Downloading,
            );
            zed::download_file(&asset.download_url, &version_dir, DownloadedFileType::GzipTar)
                .map_err(|e| format!("failed to download {ASSET_NAME}: {e}"))?;

            // Ältere Download-Versionen aufräumen
            if let Ok(entries) = std::fs::read_dir(".") {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if name.starts_with(&format!("{SERVER_NAME}-")) && name != version_dir {
                        let _ = std::fs::remove_dir_all(entry.path());
                    }
                }
            }
        }

        self.cached_server_path = Some(server_path.clone());
        Ok(server_path)
    }
}

impl zed::Extension for FluidExtension {
    fn new() -> Self {
        FluidExtension {
            cached_server_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        _worktree: &Worktree,
    ) -> Result<Command> {
        let server_path = self.server_script_path(language_server_id)?;
        zed::set_language_server_installation_status(
            language_server_id,
            &LanguageServerInstallationStatus::None,
        );

        // LSP-Prozess-cwd ist der Worktree-Root, nicht das Extension-Dir —
        // deshalb absoluter Pfad zum Script.
        let extension_dir =
            std::env::current_dir().map_err(|e| format!("cannot resolve work dir: {e}"))?;
        let server = extension_dir.join(&server_path);

        Ok(Command {
            command: zed::node_binary_path()?,
            args: vec![server.to_string_lossy().into_owned(), "--stdio".into()],
            env: Default::default(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<Value>> {
        // Reicht `lsp."fluid-language-server".settings` durch (Bin-Pfade, DDEV, Features).
        let settings = LspSettings::for_worktree(SERVER_NAME, worktree)
            .ok()
            .and_then(|s| s.settings)
            .unwrap_or_default();
        Ok(Some(settings))
    }
}

zed::register_extension!(FluidExtension);
