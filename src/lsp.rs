use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree};

use crate::config;

/// Resolves the `lin lsp` command, arguments, and environment from Zed settings and `lin.toml`.
pub fn resolve_command(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<zed::Command> {
    let cfg = config::resolve_lsp_config(language_server_id, worktree);

    if let Some(path) = cfg.binary_path {
        let env = config::ensure_lin_home_env(cfg.env, Some(&path));
        return Ok(zed::Command {
            command: path,
            args: cfg.arguments,
            env,
        });
    }

    if let Some(path) = worktree.which("lin") {
        let env = config::ensure_lin_home_env(cfg.env, Some(&path));
        return Ok(zed::Command {
            command: path,
            args: cfg.arguments,
            env,
        });
    }

    let candidates = config::lin_binary_candidates(&worktree.root_path(), &cfg.env);
    for candidate in &candidates {
        if let Some(path) = worktree.which(candidate) {
            let env = config::ensure_lin_home_env(cfg.env, Some(&path));
            return Ok(zed::Command {
                command: path,
                args: cfg.arguments,
                env,
            });
        }
    }

    let workspace_hint = config::format_manifest_hint(cfg.manifest.as_ref());
    let searched_hint = if candidates.is_empty() {
        "PATH".to_string()
    } else {
        format!("PATH or {}", candidates.join(", "))
    };

    Err(format!(
        "Unable to find `lin` binary on {searched_hint}{workspace_hint}. Install the Lin toolchain or configure `lsp.lin-lsp.binary.path` in Zed settings.json."
    ))
}

/// Returns LSP `initialization_options` configured for the current worktree.
pub fn initialization_options(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<Option<zed::serde_json::Value>> {
    let cfg = config::resolve_lsp_config(language_server_id, worktree);
    Ok(cfg.initialization_options)
}

/// Returns LSP workspace configuration (`settings`) configured for the current worktree.
pub fn workspace_configuration(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<Option<zed::serde_json::Value>> {
    let cfg = config::resolve_lsp_config(language_server_id, worktree);
    Ok(cfg.settings)
}
