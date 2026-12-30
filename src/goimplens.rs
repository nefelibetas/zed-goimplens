use std::fs;

use zed_extension_api::{self as zed, Result};

const LS_BINARY: &str = "goimplens";
const LS_GITHUB_REPO: &str = "nefelibetas/GoImplens";

struct GoImplLensExtension {
    cached_binary_path: Option<String>,
}

impl GoImplLensExtension {
    fn target_triple() -> Result<(String, String)> {
        let (platform, arch) = zed::current_platform();
        let os = match platform {
            zed::Os::Mac => "darwin",
            zed::Os::Linux => "linux",
            zed::Os::Windows => "windows",
        };
        let arch = match arch {
            zed::Architecture::X8664 => "amd64",
            zed::Architecture::X86 => "386",
            zed::Architecture::Aarch64 => "arm64",
        };
        Ok((os.to_string(), arch.to_string()))
    }

    fn language_server_binary_path(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String> {
        // 1. Prefer a binary the user built or installed themselves.
        if let Some(path) = worktree.which(LS_BINARY) {
            return Ok(path);
        }

        let binary_name = if cfg!(windows) {
            "goimplens.exe"
        } else {
            "goimplens"
        };
        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).is_ok_and(|stat| stat.is_file()) {
                return Ok(path.clone());
            }
        }
        if fs::metadata(binary_name).is_ok_and(|stat| stat.is_file()) {
            self.cached_binary_path = Some(binary_name.to_string());
            return Ok(binary_name.to_string());
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        let release = zed::latest_github_release(
            LS_GITHUB_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        )?;
        let (os, arch) = Self::target_triple()?;
        let download_url = format!(
            "https://github.com/{repo}/releases/download/{version}/goimplens-{os}-{arch}.tar.gz",
            repo = LS_GITHUB_REPO,
            version = release.version,
        );

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );
        zed::download_file(&download_url, "", zed::DownloadedFileType::GzipTar).map_err(|e| {
            format!(
                "failed to download {download_url}: {e}. \
                 If GitHub is unreachable, build `goimplens` from https://github.com/nefelibetas/GoImplens \
                 and place the binary on your PATH or in the extension directory."
            )
        })?;
        zed::make_file_executable(binary_name)?;

        self.cached_binary_path = Some(binary_name.to_string());
        Ok(binary_name.to_string())
    }
}

impl zed::Extension for GoImplLensExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        Ok(zed::Command {
            command: self.language_server_binary_path(language_server_id, worktree)?,
            args: vec![],
            env: vec![],
        })
    }
}

zed::register_extension!(GoImplLensExtension);
