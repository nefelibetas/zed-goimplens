# zed-goimplens

> Repository: https://github.com/nefelibetas/zed-goimplens

Zed extension for **GoImplLens**: Go interface implementation CodeLens.

- **Interfaces**: `N implementations` — click to list the concrete struct/type implementations.
- **Concrete methods**: `implements pkg.Interface` — click to jump to the interface method(s) the method satisfies.

The extension only downloads and launches the `goimplens` binary from the
[GoImplens](https://github.com/nefelibetas/GoImplens) releases. All analysis runs in the Go language server.

## Local development

Build the server binary:

```sh
git clone https://github.com/nefelibetas/GoImplens.git
cd GoImplens
go build -o goimplens .     # goimplens.exe on Windows
```

Make `goimplens` / `goimplens.exe` available on your `PATH`, or place it in the extension directory.
You can also point the extension at a specific binary (or directory containing it) with the
`GOIMPLENS_PATH` environment variable:

```sh
export GOIMPLENS_PATH=/path/to/goimplens          # or a directory containing goimplens
export GOIMPLENS_PATH=C:\\tools\\goimplens.exe    # Windows
```

The extension resolves the server in this order: `GOIMPLENS_PATH` → binary on `PATH` → binary in the extension
directory → downloaded GitHub release.

Then install this repository as a Zed dev extension (`zed: install dev extension`).

Check the extension crate:

```sh
cargo check --target wasm32-wasip1
```

## Zed settings

CodeLens must be enabled and the server must be added alongside `gopls`:

```json
{
  "code_lens": "on",
  "languages": {
    "Go": {
      "language_servers": ["gopls", "go-impl-lens"]
    }
  }
}
```

## Notes

- Implementation counts and method markers cover the current Go module (types declared in the module plus their interfaces). Interfaces from imported packages are used to label methods (e.g. `implements io.Reader.Read`).
- Windows paths (`file:///C:/...`) and case-insensitive path matching are handled.
- The module is cached and reloaded in the background after save/watch events; a `workspace/codeLens/refresh` request updates lenses without blocking the editor.
- Interface *reference* counts from the original golens are intentionally not included.
