# GML for Zed

GameMaker Language (GML) support for the [Zed](https://zed.dev) editor:

- **Syntax highlighting** via a permissive Tree-sitter grammar (`tree-sitter-gml/`).
  It parses real-world GML (2.3+/2024) without errors: constructors, `static`,
  function literals, structs, arrays, enums, macros, etc.
- **Language server** ([@bscotch/gml-language-server](https://www.npmjs.com/package/@bscotch/gml-language-server))
  for completion, diagnostics, go-to-definition, references, rename and formatting.
  The server is downloaded and updated automatically by the extension through
  Zed's npm APIs; it is not bundled.

## Requirements

- Node.js 22 or newer available to Zed (the language server runs on Node).
- A GameMaker project (a folder containing the `.yyp` file) opened as the
  workspace so the language server can load the project.

## Development

Clone this repository and, in Zed, run `zed: install dev extension` from the
command palette, then select the repository folder.

The Tree-sitter grammar lives in `tree-sitter-gml/` and is referenced from
`extension.toml` via the `path` field; Zed compiles both the Rust extension and
the grammar when installing the dev extension.

To check that the extension crate compiles on its own:

```sh
cargo build --release --target wasm32-wasip2
```

## Configuration

You can override the language server binary in Zed's `settings.json`:

```json
{
  "lsp": {
    "gml-language-server": {
      "binary": { "path": "gml-language-server", "arguments": ["--stdio"] }
    }
  }
}
```

## License

MIT
