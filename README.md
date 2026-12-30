# zed-goimplens

Zed extension for **GoImplLens**: CodeLens for Go interface implementation relationships.

- **Interfaces**: `N implementations: TypeA, TypeB, +N more` — click the lens to open the list of concrete types in the module that implement the interface and jump to any of them.
- **Concrete methods**: `implements pkg.Interface` — click the lens to jump to the interface method declaration. Both interfaces declared in the current module and imported/standard-library interfaces (such as `io.Writer`) are supported.

The extension is only a thin launcher: it downloads and starts the `goimplens` language server from the
[GoImplens](https://github.com/nefelibetas/GoImplens) releases. All analysis runs in the Go server.

## Preview

Interface implementation count with concrete type names (click to view implementations):

![Interface implementation count](docs/images/interface-implementations.png)

Method implementation marker — works for interfaces in the current module and for imported / standard-library interfaces such as `io.Writer` (click to jump to the interface method):

![Method implements interface](docs/images/method-implements.png)

## Settings

CodeLens must be enabled for Go, and the server must be listed alongside `gopls`:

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

Optional server settings:

```json
{
  "lsp": {
    "go-impl-lens": {
      "initialization_options": {
        "includeTests": true
      }
    }
  }
}
```

- `includeTests` (default `false`): include `_test.go` files in analysis, so mock/fake implementations declared in tests show up in interface implementation counts and method lenses.

## Server binary resolution

The extension looks for the language server in this order:

1. `GOIMPLENS_PATH` — path to the binary, or a directory containing it
2. `goimplens` on `PATH`
3. `goimplens` in the extension work directory
4. latest GitHub release asset for the current platform

Examples for step 1:

```sh
# Unix
export GOIMPLENS_PATH=/path/to/goimplens

# Windows
set GOIMPLENS_PATH=C:\path\to\goimplens.exe
```

If GitHub release downloads are blocked on your network, build the server and point `GOIMPLENS_PATH` at it.

## Supported platforms

Prebuilt release assets are published for Linux, macOS, and Windows on amd64 and arm64.

## Notes

- Implementation counts and method markers cover the current Go module. Interfaces from imported packages are used to label methods (for example `implements io.Reader`), and their declarations are resolved to source on click.
- Windows paths (`file:///C:/...`) and case-insensitive path matching are handled.
- The module is cached and reloaded in the background when declarations change; a `workspace/codeLens/refresh` request updates lenses without blocking the editor.
- Interface reference counts from the original golens are intentionally not included.

## Local development

Build the server:

```sh
git clone https://github.com/nefelibetas/GoImplens.git
cd GoImplens
go build -o goimplens .     # goimplens.exe on Windows
```

Make `goimplens` available on your `PATH`, set `GOIMPLENS_PATH`, or place it in the extension directory.
Then install this repository as a Zed dev extension (`zed: install dev extension`).

Check the extension crate:

```sh
cargo check --target wasm32-wasip1
```
