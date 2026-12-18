//! Starts `mizzle lsp` for .mizzle files: errors as you type, and formatting.

use zed_extension_api::{self as zed, settings::LspSettings, LanguageServerId, Result};

const NOT_FOUND: &str = "mizzle was not found. Install it in your project (pip install mizzle), \
     or set lsp.mizzle.binary in your Zed settings.";

struct Mizzle;

impl zed::Extension for Mizzle {
    fn new() -> Self {
        Mizzle
    }

    fn language_server_command(
        &mut self,
        id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let env = worktree.shell_env();
        // A command in the settings wins, e.g. for uv:
        // "lsp": { "mizzle": { "binary": { "path": "uv", "arguments": ["run", "mizzle", "lsp"] } } }
        let binary = LspSettings::for_worktree(id.as_ref(), worktree)
            .ok()
            .and_then(|settings| settings.binary);
        if let Some(binary) = binary {
            if let Some(path) = binary.path {
                let args = binary.arguments.unwrap_or_else(|| vec!["lsp".into()]);
                return Ok(zed::Command {
                    command: path,
                    args,
                    env,
                });
            }
        }
        // Only from the PATH: never a program inside the project, which opening a
        // repository would run.
        let command = worktree.which("mizzle").ok_or(NOT_FOUND)?;
        Ok(zed::Command {
            command,
            args: vec!["lsp".into()],
            env,
        })
    }
}

zed::register_extension!(Mizzle);
