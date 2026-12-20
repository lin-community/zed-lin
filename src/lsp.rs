use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree};

use crate::config;

/// Resolves the `lin lsp` command, arguments, and environment from Zed settings and `lin.toml`.
pub fn resolve_command(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<zed::Command> {
    let cfg = config::resolve_lsp_config(language_server_id, worktree);

    if let Some(path) = cfg.binary_path {
        return Ok(zed::Command {
            command: path,
            args: cfg.arguments,
            env: cfg.env,
        });
    }

    if let Some(path) = worktree.which("lin") {
        return Ok(zed::Command {
            command: path,
            args: cfg.arguments,
            env: cfg.env,
        });
    }

    let workspace_hint = match cfg.manifest {
        Some(ref m) => match m.package_name {
            Some(ref name) => format!(" (detected `lin.toml` for package `{name}`)"),
            None if m.is_workspace => " (detected `lin.toml` workspace)".to_string(),
            None => " (detected `lin.toml`)".to_string(),
        },
        None => String::new(),
    };

    Err(format!(
        "Unable to find `lin` binary on PATH{workspace_hint}. Install the Lin toolchain or configure `lsp.lin-lsp.binary.path` in Zed settings.json."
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
