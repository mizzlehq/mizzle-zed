# mizzle for Zed

Support for `.mizzle` schema files of [mizzle](https://github.com/mizzlehq/mizzle), a typed
async ORM for PostgreSQL. See the
[schema language guide](https://mizzle.readthedocs.io/en/latest/guide/schema-language/).

- **Colors** from [tree-sitter-mizzle](https://github.com/mizzlehq/tree-sitter-mizzle). The
  query of a view gets SQL colors.
- **Errors as you type**, with the line, from `mizzle lsp`.
- **Format** (and format on save), the same layout as `mizzle format`.
- **Outline** of tables, views, enums, roles and columns.

## Setup

Install mizzle in your project (0.4.0 or newer), so `mizzle` is on your PATH:

```bash
pip install mizzle   # or: uv add mizzle
```

If `mizzle` is only in the project's virtual environment (uv), tell Zed how to start it, in
your Zed settings:

```json
{
  "lsp": {
    "mizzle": {
      "binary": { "path": "uv", "arguments": ["run", "mizzle", "lsp"] }
    }
  }
}
```

The extension never runs a program from inside the project by itself. A project's own
`.zed/settings.json` could also set this command: Zed opens projects you have not trusted
in Restricted Mode, where project settings are not applied and no language server runs.

## Install from this folder

Until the extension is in Zed's extension list: in Zed, run **zed: install dev extension**
and pick this folder. Zed needs Rust installed with
[rustup](https://www.rust-lang.org/tools/install) to build it.

## Develop

```bash
cargo clippy -- -D warnings
cargo build --release --target wasm32-wasip2   # what Zed builds
```

The grammar's commit is pinned in `extension.toml`. After a change to the grammar, update
`rev` there and the queries in `languages/mizzle/`.

## License

[MIT](LICENSE)
