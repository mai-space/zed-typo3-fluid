# TYPO3 Fluid for Zed

Zed extension with language support for [TYPO3 Fluid](https://docs.typo3.org/permalink/t3coreapi:fluid) templates: highlighting, snippets, and a language server.

## Features

- Syntax highlighting via [tree-sitter-fluid](https://github.com/balatD/tree-sitter-fluid)
- Brackets, folds, outline, CSS/JS injections
- Snippets for common ViewHelpers
- **Language server** (`fluid-language-server`):
  - Completion for ViewHelper tags and attributes
  - Hover documentation
  - Schema validation / optional live analysis via `typo3`/`fluid` (DDEV-aware)

## Install (development)

Requirements: Rust with the `wasm32-wasip2` target (`rustup target add wasm32-wasip2`). Zed provides Node for the language server.

1. In Zed: `zed: install dev extension`
2. Select this directory (first build compiles the grammar + WASM)
3. Open a fixture, e.g. `test/fixtures/tag-viewhelpers.fluid.html`
4. Type `<f:` for completion; hover a ViewHelper; use snippet `f:for` + Tab

Logs: `zed --foreground` or `zed: open log`.

## File detection

| Suffix | Auto |
| --- | --- |
| `*.fluid.html`, `*.fluid.htm`, `*.fluid.txt`, `*.fluid` | yes |
| `*.html` with a Fluid marker on line 1 | yes (`first_line_pattern`) |
| Templates under `Resources/Private/**` | via Zed `file_types` |

```json
{
  "file_types": {
    "Fluid": [
      "**/Resources/Private/**/*.html",
      "**/ContentBlocks/**/templates/*.html"
    ]
  }
}
```

## LSP settings

```json
{
  "lsp": {
    "fluid-language-server": {
      "settings": {
        "bin": { "useDdevIfAvailable": true, "fluid": { "path": "", "args": [] } },
        "features": {
          "liveTemplateAnalysis": true,
          "generateViewHelperSchema": true
        }
      }
    }
  }
}
```

## Language server: local vs release

- **Dev:** `src/lib.rs` prefers `server/server.js` from this directory.
- **Published:** falls back to GitHub release asset `fluid-language-server.tar.gz` (`server.js` + `viewhelpers.json`) from `mai-space/zed-typo3-fluid`.

## Credits

See [NOTICE.md](NOTICE.md). Grammar and LSP basis: balatD / FriendsOfTYPO3.
