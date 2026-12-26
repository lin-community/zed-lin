use std::collections::HashMap;

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Worktree};

pub const MANIFEST_FILE: &str = "lin.toml";
pub const DEFAULT_LSP_SUBCOMMAND: &str = "lsp";

/// Parsed metadata from a workspace `lin.toml` manifest.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkspaceManifest {
    pub package_name: Option<String>,
    pub lin_version: Option<String>,
    pub is_workspace: bool,
}

/// Resolved configuration for launching and configuring `lin lsp`.
#[derive(Debug, Clone)]
pub struct ResolvedLspConfig {
    pub binary_path: Option<String>,
    pub arguments: Vec<String>,
    pub env: Vec<(String, String)>,
    pub initialization_options: Option<zed::serde_json::Value>,
    pub settings: Option<zed::serde_json::Value>,
    pub manifest: Option<WorkspaceManifest>,
}

fn unquote_toml_value(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let first = trimmed.as_bytes()[0];
    if first == b'"' || first == b'\'' {
        let quote = first as char;
        let rest = &trimmed[1..];
        if let Some(end) = rest.find(quote) {
            return Some(rest[..end].to_string());
        }
        return None;
    }
    let without_comment = trimmed.split('#').next().unwrap_or("").trim();
    if without_comment.is_empty() {
        None
    } else {
        Some(without_comment.to_string())
    }
}

/// Parses basic `[package]` and `[workspace]` metadata from `lin.toml`.
pub fn parse_manifest(contents: &str) -> WorkspaceManifest {
    let mut manifest = WorkspaceManifest::default();
    let mut section = String::new();

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            if section == "workspace" {
                manifest.is_workspace = true;
            }
            continue;
        }
        if section == "package" {
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                if key == "name" {
                    manifest.package_name = unquote_toml_value(val);
                } else if key == "lin" {
                    manifest.lin_version = unquote_toml_value(val);
                }
            }
        }
    }

    manifest
}

/// Attempts to read and parse `lin.toml` from the given Zed worktree.
pub fn read_workspace_manifest(worktree: &Worktree) -> Option<WorkspaceManifest> {
    let contents = worktree.read_text_file(MANIFEST_FILE).ok()?;
    Some(parse_manifest(&contents))
}

/// Merges custom environment overrides into a base shell environment list.
pub fn merge_env(
    mut base: Vec<(String, String)>,
    overrides: Option<&HashMap<String, String>>,
) -> Vec<(String, String)> {
    if let Some(custom_env) = overrides {
        for (key, value) in custom_env {
            base.retain(|(k, _)| k != key);
            base.push((key.clone(), value.clone()));
        }
    }
    base
}

/// Extracts optional fallback `arguments` array from `lsp.lin-lsp.settings`.
pub fn extract_settings_args(settings: Option<&zed::serde_json::Value>) -> Option<Vec<String>> {
    let arr = settings?.get("arguments")?.as_array()?;
    let args: Vec<String> = arr
        .iter()
        .filter_map(|v| v.as_str().map(ToString::to_string))
        .collect();
    if args.is_empty() {
        None
    } else {
        Some(args)
    }
}

/// Extracts optional fallback `bin` path from `lsp.lin-lsp.settings`.
pub fn extract_settings_bin(settings: Option<&zed::serde_json::Value>) -> Option<String> {
    let path = settings?.get("bin")?.as_str()?.trim();
    if path.is_empty() {
        None
    } else {
        Some(path.to_string())
    }
}

/// Looks up a non-empty environment variable value from a `(key, value)` slice.
pub fn env_value<'a>(env: &'a [(String, String)], key: &str) -> Option<&'a str> {
    env.iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.trim())
        .filter(|v| !v.is_empty())
}

fn join_path(base: &str, suffix: &str) -> String {
    let trimmed = base.trim_end_matches('/');
    if trimmed.is_empty() {
        format!("/{suffix}")
    } else {
        format!("{trimmed}/{suffix}")
    }
}

/// Builds deduplicated, Wasm-safe candidate paths for locating `lin` via `Worktree::which`.
///
/// Checks workspace-local `.lin/bin/lin` and `lin/.lin/bin/lin`, `$LIN_HOME/bin/lin`,
/// `$LIN_HOME/.lin/bin/lin`, and `$HOME/.lin/bin/lin` (derived strictly from `worktree` env).
pub fn lin_binary_candidates(worktree_root: &str, env: &[(String, String)]) -> Vec<String> {
    let mut candidates = Vec::new();
    let mut push_unique = |path: String| {
        if !path.is_empty() && !candidates.contains(&path) {
            candidates.push(path);
        }
    };

    let root = worktree_root.trim();
    if !root.is_empty() {
        push_unique(join_path(root, ".lin/bin/lin"));
        push_unique(join_path(root, "lin/.lin/bin/lin"));
    }

    if let Some(lin_home) = env_value(env, "LIN_HOME") {
        push_unique(join_path(lin_home, "bin/lin"));
        push_unique(join_path(lin_home, ".lin/bin/lin"));
    }

    if let Some(home) = env_value(env, "HOME").or_else(|| env_value(env, "USERPROFILE")) {
        push_unique(join_path(home, ".lin/bin/lin"));
    }

    candidates
}

/// Infers `LIN_HOME` from a `<base>/.lin/bin/lin` binary path when `LIN_HOME` is unset.
pub fn infer_lin_home_from_binary(binary_path: &str) -> Option<String> {
    let normalized = binary_path.trim().replace('\\', "/");
    let base = normalized.strip_suffix("/.lin/bin/lin")?;
    if base.is_empty() {
        None
    } else {
        Some(base.to_string())
    }
}

/// Preserves an existing `LIN_HOME` in `env`, or propagates one inferred from `resolved_bin`.
pub fn ensure_lin_home_env(
    mut env: Vec<(String, String)>,
    resolved_bin: Option<&str>,
) -> Vec<(String, String)> {
    if env_value(&env, "LIN_HOME").is_some() {
        return env;
    }
    if let Some(inferred) = resolved_bin.and_then(infer_lin_home_from_binary) {
        env.retain(|(k, _)| k != "LIN_HOME");
        env.push(("LIN_HOME".to_string(), inferred));
    }
    env
}

/// Formats a concise `lin.toml` context string for diagnostics when `lin` is not found.
pub fn format_manifest_hint(manifest: Option<&WorkspaceManifest>) -> String {
    match manifest {
        Some(m) => {
            let mut details = Vec::new();
            if let Some(ref name) = m.package_name {
                details.push(format!("package `{name}`"));
            } else if m.is_workspace {
                details.push("workspace".to_string());
            }
            if let Some(ref ver) = m.lin_version {
                details.push(format!("requires lin {ver}"));
            }
            if details.is_empty() {
                " (detected `lin.toml`)".to_string()
            } else {
                format!(" (detected `lin.toml`: {})", details.join(", "))
            }
        }
        None => String::new(),
    }
}

/// Resolves `LspSettings` and `lin.toml` manifest metadata for the worktree.
pub fn resolve_lsp_config(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> ResolvedLspConfig {
    let lsp_settings = LspSettings::for_worktree(language_server_id.as_ref(), worktree).ok();
    let binary_settings = lsp_settings.as_ref().and_then(|s| s.binary.as_ref());
    let settings = lsp_settings.as_ref().and_then(|s| s.settings.clone());
    let initialization_options = lsp_settings
        .as_ref()
        .and_then(|s| s.initialization_options.clone());

    let binary_path = binary_settings
        .and_then(|b| b.path.clone())
        .filter(|p| !p.trim().is_empty())
        .or_else(|| extract_settings_bin(settings.as_ref()));

    let arguments = binary_settings
        .and_then(|b| b.arguments.clone())
        .filter(|a| !a.is_empty())
        .or_else(|| extract_settings_args(settings.as_ref()))
        .unwrap_or_else(|| vec![DEFAULT_LSP_SUBCOMMAND.to_string()]);

    let env = merge_env(
        worktree.shell_env(),
        binary_settings.and_then(|b| b.env.as_ref()),
    );
    let manifest = read_workspace_manifest(worktree);

    ResolvedLspConfig {
        binary_path,
        arguments,
        env,
        initialization_options,
        settings,
        manifest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_package_manifest() {
        let toml = r#"
# Lin package manifest
[package]
name = "demo_pkg"
version = "0.1.0"
lin = ">=0.18.0" # min toolchain version

[dependencies]
"#;
        let parsed = parse_manifest(toml);
        assert_eq!(parsed.package_name.as_deref(), Some("demo_pkg"));
        assert_eq!(parsed.lin_version.as_deref(), Some(">=0.18.0"));
        assert!(!parsed.is_workspace);
    }

    #[test]
    fn parses_workspace_manifest() {
        let toml = r#"
[workspace]
members = ["a", "b"]
"#;
        let parsed = parse_manifest(toml);
        assert!(parsed.is_workspace);
        assert_eq!(parsed.package_name, None);
    }

    #[test]
    fn merges_env_overrides_in_place() {
        let base = vec![
            ("PATH".to_string(), "/usr/bin".to_string()),
            ("LIN_HOME".to_string(), "/old".to_string()),
        ];
        let mut overrides = HashMap::new();
        overrides.insert("LIN_HOME".to_string(), "/new".to_string());
        overrides.insert("RUST_LOG".to_string(), "debug".to_string());

        let merged = merge_env(base, Some(&overrides));
        assert!(merged.contains(&("PATH".to_string(), "/usr/bin".to_string())));
        assert!(merged.contains(&("LIN_HOME".to_string(), "/new".to_string())));
        assert!(!merged.contains(&("LIN_HOME".to_string(), "/old".to_string())));
        assert!(merged.contains(&("RUST_LOG".to_string(), "debug".to_string())));
    }

    #[test]
    fn extracts_fallback_settings_fields() {
        let val = zed::serde_json::json!({
            "bin": "/opt/lin/bin/lin",
            "arguments": ["lsp", "--stdio"]
        });
        assert_eq!(
            extract_settings_bin(Some(&val)).as_deref(),
            Some("/opt/lin/bin/lin")
        );
        assert_eq!(
            extract_settings_args(Some(&val)),
            Some(vec!["lsp".to_string(), "--stdio".to_string()])
        );
    }

    #[test]
    fn builds_deduplicated_lin_binary_candidates() {
        let env = vec![
            ("LIN_HOME".to_string(), "/opt/lin/".to_string()),
            ("HOME".to_string(), "/Users/dev".to_string()),
        ];
        let cands = lin_binary_candidates("/Users/dev/proj/", &env);
        assert_eq!(
            cands,
            vec![
                "/Users/dev/proj/.lin/bin/lin".to_string(),
                "/Users/dev/proj/lin/.lin/bin/lin".to_string(),
                "/opt/lin/bin/lin".to_string(),
                "/opt/lin/.lin/bin/lin".to_string(),
                "/Users/dev/.lin/bin/lin".to_string(),
            ]
        );
    }

    #[test]
    fn deduplicates_when_lin_home_matches_home_or_root() {
        let env = vec![
            ("LIN_HOME".to_string(), "/Users/dev".to_string()),
            ("HOME".to_string(), "/Users/dev".to_string()),
        ];
        let cands = lin_binary_candidates("/Users/dev", &env);
        assert_eq!(
            cands,
            vec![
                "/Users/dev/.lin/bin/lin".to_string(),
                "/Users/dev/lin/.lin/bin/lin".to_string(),
                "/Users/dev/bin/lin".to_string(),
            ]
        );
    }

    #[test]
    fn handles_missing_root_and_env() {
        assert!(lin_binary_candidates("", &[]).is_empty());
        let env = vec![("USERPROFILE".to_string(), "C:/Users/dev".to_string())];
        assert_eq!(
            lin_binary_candidates("", &env),
            vec!["C:/Users/dev/.lin/bin/lin".to_string()]
        );
    }

    #[test]
    fn preserves_or_infers_lin_home_env() {
        let existing = vec![("LIN_HOME".to_string(), "/custom/lin".to_string())];
        let preserved = ensure_lin_home_env(existing, Some("/other/.lin/bin/lin"));
        assert_eq!(env_value(&preserved, "LIN_HOME"), Some("/custom/lin"));

        let empty: Vec<(String, String)> = vec![("PATH".to_string(), "/usr/bin".to_string())];
        let inferred = ensure_lin_home_env(empty, Some("/repo/lin/.lin/bin/lin"));
        assert_eq!(env_value(&inferred, "LIN_HOME"), Some("/repo/lin"));

        let plain = ensure_lin_home_env(vec![], Some("/usr/local/bin/lin"));
        assert_eq!(env_value(&plain, "LIN_HOME"), None);
    }

    #[test]
    fn formats_manifest_hint_with_version() {
        let pkg = WorkspaceManifest {
            package_name: Some("demo".to_string()),
            lin_version: Some(">=0.18.0".to_string()),
            is_workspace: false,
        };
        assert_eq!(
            format_manifest_hint(Some(&pkg)),
            " (detected `lin.toml`: package `demo`, requires lin >=0.18.0)"
        );

        let ws = WorkspaceManifest {
            package_name: None,
            lin_version: None,
            is_workspace: true,
        };
        assert_eq!(
            format_manifest_hint(Some(&ws)),
            " (detected `lin.toml`: workspace)"
        );

        assert_eq!(format_manifest_hint(None), "");
    }
}
