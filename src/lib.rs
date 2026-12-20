mod config;
mod highlights;
mod lsp;

use zed_extension_api::{
    self as zed,
    lsp::{Completion, Symbol},
    CodeLabel, LanguageServerId, Result, Worktree,
};

struct LinExtension;

impl zed::Extension for LinExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        lsp::resolve_command(language_server_id, worktree)
    }

    fn language_server_initialization_options(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        lsp::initialization_options(language_server_id, worktree)
    }

    fn language_server_workspace_configuration(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Option<zed::serde_json::Value>> {
        lsp::workspace_configuration(language_server_id, worktree)
    }

    fn label_for_completion(
        &self,
        _language_server_id: &LanguageServerId,
        completion: Completion,
    ) -> Option<CodeLabel> {
        highlights::label_for_completion(completion)
    }

    fn label_for_symbol(
        &self,
        _language_server_id: &LanguageServerId,
        symbol: Symbol,
    ) -> Option<CodeLabel> {
        highlights::label_for_symbol(symbol)
    }
}

zed::register_extension!(LinExtension);
