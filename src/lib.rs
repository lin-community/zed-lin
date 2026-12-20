use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result, Worktree};

struct LinExtension;

impl LinExtension {
    fn resolve_command(
        &self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
        let binary_settings = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());

        let args = binary_settings
            .and_then(|b| b.arguments.clone())
            .unwrap_or_else(|| vec!["lsp".to_string()]);

        let mut env = worktree.shell_env();
        if let Some(custom_env) = binary_settings.and_then(|b| b.env.as_ref()) {
            for (key, value) in custom_env {
                env.retain(|(k, _)| k != key);
                env.push((key.clone(), value.clone()));
            }
        }

        if let Some(path) = binary_settings.and_then(|b| b.path.clone()) {
            if !path.is_empty() {
                return Ok(zed::Command {
                    command: path,
                    args,
                    env,
                });
            }
        }

        if let Some(path) = worktree.which("lin") {
            return Ok(zed::Command {
                command: path,
                args,
                env,
            });
        }

        Err(
            "Unable to find `lin` binary on PATH. Install the Lin toolchain or configure `lsp.lin-lsp.binary.path` in Zed settings.json."
                .to_string(),
        )
    }
}

impl zed::Extension for LinExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        self.resolve_command(language_server_id, worktree)
    }
}

zed::register_extension!(LinExtension);
