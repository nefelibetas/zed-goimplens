use std::fs;

use zed_extension_api::{self as zed, Result};

const LS_BINARY: &str = "goimplens";
const LS_GITHUB_REPO: &str = "nefelibetas/GoImplens";
const LS_PATH_ENV: &str = "GOIMPLENS_PATH";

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

    fn resolve_configured_path(worktree: &zed::Worktree) -> Option<String> {
        let value = worktree
            .shell_env()
            .into_iter()
            .find(|(key, _)| key == LS_PATH_ENV)
            .map(|(_, value)| value)?;
        let trimmed = value.trim().trim_matches('"').trim_matches('\'');
        if trimmed.is_empty() {
            return None;
        }
        if fs::metadata(trimmed).is_ok_and(|stat| stat.is_file()) {
            return Some(trimmed.to_string());
        }
        // Allow configuring a directory containing the binary.
        let candidate = if cfg!(windows) {
            format!("{}\\goimplens.exe", trimmed.trim_end_matches(['/', '\\']))
        } else {
            format!("{}/goimplens", trimmed.trim_end_matches('/'))
        };
        if fs::metadata(&candidate).is_ok_and(|stat| stat.is_file()) {
            return Some(candidate);
        }
        None
    }

    fn language_server_binary_path(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<String> {
        // 1. Explicit path configured through $GOIMPLENS_PATH.
        if let Some(path) = Self::resolve_configured_path(worktree) {
            return Ok(path);
        }

        // 2. Prefer a binary the user built or installed themselves.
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
                 and set GOIMPLENS_PATH to the binary (or its directory), or place the binary on your PATH."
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
