//! GML (GameMaker Language) support for Zed.

use std::env;
use std::fs;

use zed::settings::LspSettings;
use zed_extension_api::{self as zed, LanguageServerId, Result};

const PACKAGE_NAME: &str = "@bscotch/gml-language-server";
const SERVER_PATH: &str = "node_modules/@bscotch/gml-language-server/dist/cli.js";
const LANGUAGE_SERVER_ID: &str = "gml-language-server";

struct GmlExtension {
    cached_server_path: Option<String>,
}

impl GmlExtension {
    fn is_file(path: &str) -> bool {
        fs::metadata(path).is_ok_and(|stat| stat.is_file())
    }

    fn server_script_path(&mut self, language_server_id: &LanguageServerId) -> Result<String> {
        if let Some(cached) = &self.cached_server_path {
            if Self::is_file(cached) {
                return Ok(cached.clone());
            }
        }

        let path = env::current_dir()
            .map_err(|err| err.to_string())?
            .join(SERVER_PATH)
            .to_string_lossy()
            .to_string();

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let version = zed::npm_package_latest_version(PACKAGE_NAME)?;

        if !Self::is_file(&path)
            || zed::npm_package_installed_version(PACKAGE_NAME)?.as_ref() != Some(&version)
        {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Downloading,
            );

            let result = zed::npm_install_package(PACKAGE_NAME, &version);

            match result {
                Ok(()) => {
                    if !Self::is_file(&path) {
                        return Err(format!(
                            "installed package '{PACKAGE_NAME}' did not contain the expected path '{path}'",
                        ));
                    }
                }
                Err(error) => {
                    if !Self::is_file(&path) {
                        return Err(error);
                    }
                }
            }
        }

        self.cached_server_path = Some(path.clone());

        Ok(path)
    }
}

impl zed::Extension for GmlExtension {
    fn new() -> Self {
        Self {
            cached_server_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        // Allow overriding the binary from settings.json:
        // "lsp": { "gml-language-server": { "binary": { "path": "...", "arguments": ["--stdio"] } } }
        if let Ok(settings) = LspSettings::for_worktree(LANGUAGE_SERVER_ID, worktree) {
            if let Some(binary) = settings.binary {
                let path = binary
                    .path
                    .ok_or_else(|| "missing `path` in lsp.gml-language-server.binary".to_string())?;
                let args = binary
                    .arguments
                    .unwrap_or_else(|| vec!["--stdio".to_string()]);
                let env = binary
                    .env
                    .map(|vars| vars.into_iter().collect())
                    .unwrap_or_default();
                return Ok(zed::Command {
                    command: path,
                    args,
                    env,
                });
            }
        }

        let server_path = self.server_script_path(language_server_id)?;

        Ok(zed::Command {
            command: zed::node_binary_path()?,
            args: vec![server_path, "--stdio".to_string()],
            env: Default::default(),
        })
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .map(|settings| settings.initialization_options)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        LspSettings::for_worktree(language_server_id.as_ref(), worktree)
            .map(|settings| settings.settings)
    }
}

zed::register_extension!(GmlExtension);
