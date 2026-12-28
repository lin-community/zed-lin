# zed-lin

Official community [Zed](https://zed.dev) editor extension for the [Lin programming language](https://github.com/linlang-dev/lin).

## Features

- Tree-sitter syntax highlighting for both **Lin** (`.lin`) and **Lin Spec** (`.lins` sidecar contract files) powered by [`lin-community/tree-sitter-lin`](https://github.com/lin-community/tree-sitter-lin)
- Bracket matching, auto-indentation, comment toggling (`//`, `///`, `/* */`), document outline, textobjects (`.lin`), runnables (`Main`, `@Test`, `@Bench`), and syntax-highlighted completion/symbol labels
- Hard-tab formatting defaults (`tab_size = 4`, `hard_tabs = true`) matching `lin fmt`
- Language Server Protocol integration via `lin lsp` for both `Lin` (`.lin`) and `Lin Spec` (`.lins`) with `lin.toml` workspace detection, automatic `$LIN_HOME` / `.lin/bin/lin` discovery, and configurable binary path, arguments, environment, `initialization_options`, and workspace `settings`

## Module Layout

- `src/config.rs` — `lin.toml` manifest parsing and Zed `LspSettings` resolution
- `src/lsp.rs` — `lin lsp` command resolution, initialization options, and workspace configuration
- `src/highlights.rs` — syntax-highlighted completion and symbol labels matching `languages/lin/highlights.scm` and `languages/lins/highlights.scm`
- `src/lib.rs` — `zed::Extension` wiring and registration
- `languages/lin/` — Zed language configuration and Tree-sitter queries for `.lin`
- `languages/lins/` — Zed language configuration and Tree-sitter queries for `.lins` (Lin Spec)

## Prerequisites

Install the `lin` toolchain and ensure `lin` is on your `PATH`, or specify its path and options in Zed's `settings.json`:

```json
{
  "lsp": {
    "lin-lsp": {
      "binary": {
        "path": "/path/to/lin",
        "arguments": ["lsp"],
        "env": {
          "LIN_HOME": "/path/to/lin-home"
        }
      },
      "initialization_options": {},
      "settings": {}
    }
  }
}
```

## Development & Verification

```bash
cargo fmt --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --target wasm32-wasip1 --release
```

## Install as a Dev Extension in Zed

1. Clone this repository locally:

   ```bash
   git clone https://github.com/lin-community/zed-lin.git
   ```

2. Ensure Rust with the `wasm32-wasip1` target is installed (Zed compiles Dev Extensions to WebAssembly on load):

   ```bash
   rustup target add wasm32-wasip1
   ```

3. Open Zed, open the Command Palette (`Cmd+Shift+P` / `Ctrl+Shift+P`), and run:

   ```text
   zed: install dev extension
   ```

4. Select the cloned `zed-lin` directory. Open any `.lin` or `.lins` file to activate syntax highlighting and `lin lsp`.

## Publishing to `zed-industries/extensions`

To make the extension available in Zed's official extension registry:

1. Push `zed-lin` to `https://github.com/lin-community/zed-lin` (ensure `extension.toml` version and `Cargo.toml` version match).
2. Fork [`zed-industries/extensions`](https://github.com/zed-industries/extensions).
3. Add this repository as a Git submodule at `extensions/lin`:

   ```bash
   git submodule add https://github.com/lin-community/zed-lin.git extensions/lin
   ```

4. Register the extension in `extensions.toml` (sorted alphabetically):

   ```toml
   [lin]
   submodule = "extensions/lin"
   version = "0.2.0"
   ```

5. Open a Pull Request against `zed-industries/extensions` following their contribution checklist.

## License

Apache-2.0. See [LICENSE](LICENSE).
