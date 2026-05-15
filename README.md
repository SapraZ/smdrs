# smdrs

Static Markdown Rust Server — a small, production-friendly tool that serves HTML generated from local Markdown files.

What it does
- Watches the `articles/` directory for `*.md` files, converts them to HTML, and writes the outputs to `processed/`.
- Serves a simple homepage listing generated articles and serves the static HTML files over HTTP.
- Uses `warp` for the HTTP server, `notify` for filesystem watching, and a minimal Markdown renderer.

How it works
- At startup the binary scans `articles/` for Markdown files and processes each into `processed/<name>.html`.
- A background file watcher refreshes processed files on changes.
- The HTTP server serves the homepage at `/` (list of articles) and static files from the `processed/` directory.
- Defaults are: articles directory = `articles`, processed output = `processed`, server address = `127.0.0.1:3030`.

Features
- Zero-configuration defaults for quick local use.
- Live rebuilds on file changes.
- Minimal, dependency-light Rust implementation.

Quickstart

1) Build (debug):

```bash
cargo build
```

2) Run locally with logs enabled:

```bash
RUST_LOG=info cargo run
```

3) Open the site in your browser:

```
http://127.0.0.1:3030/
```

Notes
- The current implementation uses hard-coded directories and port (see `src/main.rs`). If you need custom paths or ports, add CLI args or env-based configuration.

Repository layout

- `Cargo.toml` — Rust package manifest.
- `src/` — Rust source code (entry point: `src/main.rs`).
- `articles/` — Markdown source files.
- `processed/` — Generated HTML output.

Development

- Format: `cargo fmt`
- Lint: `cargo clippy`
- Test: `cargo test`
- Run in release mode for production-like performance:

```bash
cargo run --release
```

Logging
- Uses `env_logger`. Control verbosity with `RUST_LOG`, e.g. `RUST_LOG=info` or `RUST_LOG=debug`.

Extending / Contributing
- Want custom input/output paths, a CLI, or templating? Open an issue or submit a PR.
- Suggested improvements:
	- Add configurable CLI args or env vars for directories and bind address.
	- Add templating support and per-article metadata (title, date, tags).
	- Add tests and CI for build checks and linting.

Contributing

Contributions are welcome — please open an issue to discuss larger changes before implementing them. For small fixes and improvements, open a pull request.

License

This repository currently has no license file. Add a `LICENSE` to declare the project's license.

Troubleshooting

- If the server fails to start, check that `articles/` exists and contains readable `.md` files and that port `3030` is free.
- If files are not updated on change, ensure inotify limits on your system are sufficient (Linux) or that the watcher has permission to read the directory.

Credits

- Built with `warp`, `notify`, and `env_logger`.

----
