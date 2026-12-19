<p align="center">
  <img src="app-icon.png" alt="Recon" width="220" height="220">
</p>

<p align="center">
  An open source database client for macOS, Windows, and Linux — supporting MySQL, PostgreSQL, SQLite, SQL Server, Redis, and MongoDB with built-in drivers.
</p>

<p align="center">
  <strong>No login. No AI.</strong> Your connections stay on your machine, and credentials stay in your OS keyring.
</p>

<p align="center">
  <a href="https://recon.razorkode.com"><strong>Product Page &amp; Downloads</strong></a> ·
  <a href="https://github.com/fylzero/recon/releases/latest">Latest Releases</a> ·
  <a href="https://buymeacoffee.com/fylzero">Buy Me a Coffee</a>
</p>

<p align="center">
  <img src="docs/demo.gif" alt="Recon demo showing table browsing, SQL editor, and schema diagrams" width="100%">
</p>

## Install

Download installers for **macOS (Apple Silicon)**, **Windows (x64 & ARM64)**, and **Linux (AppImage, `.deb`, `.rpm`)** at **[recon.razorkode.com](https://recon.razorkode.com)** or from [GitHub Releases](https://github.com/fylzero/recon/releases/latest).

On macOS with [Homebrew](https://brew.sh):

```sh
brew install fylzero/tap/recon
```

## Development

Built with [Tauri](https://v2.tauri.app/), Vue, and Rust. Prerequisites: **Bun**, **Rust**, and platform build tools ([Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) — on Debian/Ubuntu also install `libdbus-1-dev` for the system keyring).

```bash
git clone https://github.com/fylzero/recon.git
cd recon
bun install
bun run tauri dev # Windows: bunx tauri dev
```

Build a release bundle with `bun run tauri build` (`bunx tauri build` on Windows). Run checks with `cd src-tauri && cargo test` and `bunx vue-tsc --noEmit`.

Release docs: [macOS](docs/macos-releases.md) · [Windows](docs/windows-releases.md) · [Linux](docs/linux-releases.md) · [Contributing](CONTRIBUTING.md)

## License

MIT — see [LICENSE](LICENSE). Copyright (c) 2026 RazorKode LLC.
