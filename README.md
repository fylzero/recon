<p align="center">
  <img src="app-icon.png" alt="Recon" width="240" height="240">
</p>

<p align="center">
  A database client for macOS, Windows, and Linux. Connect to MySQL, PostgreSQL, SQLite, SQL Server, Redis, and MongoDB with built-in drivers—no additional software required. No account, no cloud: your connections stay on your machine, and your credentials stay in the macOS Keychain, Windows Credential Manager, or the Linux system keyring.
</p>

<p align="center">
  <strong>No login. No AI.</strong> No account, sign-up, or third-party sign-in—and no AI features, now or ever.
</p>

<p align="center">
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-macos-arm64.dmg"><img src="docs/download-macos.svg" alt="Download Recon for macOS" height="48"></a>
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-windows-x64.exe"><img src="docs/download-windows.svg" alt="Download Recon for Windows" height="48"></a>
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.AppImage"><img src="docs/download-linux.svg" alt="Download Recon for Linux" height="48"></a>
</p>

<p align="center">
  Also available:
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-windows-arm64.exe">Windows ARM64</a> ·
  Linux <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.deb">.deb</a>,
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.rpm">.rpm</a> ·
  Linux ARM64 <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-arm64.AppImage">AppImage</a>,
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-arm64.deb">.deb</a>,
  <a href="https://github.com/fylzero/recon/releases/latest/download/Recon-linux-arm64.rpm">.rpm</a>
</p>

<p align="center">
  <a href="https://buymeacoffee.com/fylzero"><img src="docs/buy-me-a-coffee.svg" alt="Buy me a coffee" height="40"></a>
</p>

## About

Recon is an open-source database client for macOS, Windows, and Linux, built with Tauri, Vue, and Rust. It works with MySQL, PostgreSQL, SQLite, SQL Server, Redis, and MongoDB without separate database drivers or command-line tools.

**Key characteristics:**

- **Open source**: Free to use and modify under the MIT license
- **Privacy-focused**: Database credentials stored exclusively in the macOS Keychain, Windows Credential Manager, or the Linux system keyring
- **No external dependencies**: MySQL, PostgreSQL, SQLite, SQL Server, Redis, and MongoDB drivers compiled directly into the app
- **No account, no cloud**: Connections and queries go straight from your machine to your database. Amazon S3 backups are opt-in and use your own AWS account
- **Native app**: A Tauri shell with a Rust backend, not a bundled browser

## Features

**Connection Management**
- Multiple database connections with organized grouping
- Secure password storage in the macOS Keychain, Windows Credential Manager, or the Linux system keyring
- SSH tunnel support for remote databases
- SSL/TLS encryption for MySQL, PostgreSQL, and SQL Server
- AWS IAM authentication support
- Connection testing before saving

**Data Browsing & Editing**
- Browse tables with filtering, sorting, and pagination
- Visual filter builder with support for complex conditions
- Edit cells inline with immediate feedback
- Insert, update, and delete rows
- Find and replace across table data
- Copy data in multiple formats

**Query Editor**
- SQL syntax highlighting with CodeMirror
- Execute multiple statements in sequence
- Query history tracking
- Save and organize frequently used queries
- View query execution time and row counts

**Schema Management**
- View and edit table structure (columns, indexes, foreign keys)
- Visual schema diagrams showing table relationships
- Create, rename, and drop databases/schemas
- Create and modify tables
- Add and alter columns and indexes
- Truncate and drop tables

**Redis**
- Browse keys with SCAN, grouped into folders by `:` (or any separator), filtered by pattern or type
- View and edit strings (text, JSON, or hex), hashes, lists, sets, and sorted sets; add and remove stream entries
- Create, rename, expire, and delete keys, including several at once
- A command console with history, for anything the browser doesn't cover
- Works over SSH tunnels and TLS, and with ACL users
- Also works with Valkey, KeyDB, and Dragonfly

**MongoDB**
- Browse databases and collections, with document counts
- Find documents with a filter, sort, and projection in shell syntax, like `{ age: { $gt: 30 } }`, a page at a time
- See documents in a table or as JSON; edit fields in the table, or whole documents as text that keeps types like `NumberLong`, `ISODate`, and `ObjectId`
- Insert, duplicate, and delete documents, and see each collection's indexes
- A console for command documents and common shell commands, such as `db.users.find(…)`, `aggregate`, `updateMany`, and `createIndex`
- Connects by host and port (including through an SSH tunnel) or with a `mongodb://` or `mongodb+srv://` connection string, over TLS

**Data Import & Export**
- Export tables to SQL, CSV, or JSON formats
- Import data from SQL, CSV, or JSON files
- Backup and restore entire databases
- Back up to Amazon S3 and restore or import `.sql` files from it, streamed without saving to disk, through the AWS CLI and its profiles (also works with S3-compatible storage)
- Export filtered data or entire tables
- Row-level import and export options

**Database Support**
- **MySQL**: Full support with SSL/TLS
- **MariaDB**: Its own database type, using the MySQL driver. Logins that use the ed25519 or PARSEC authentication plugins aren't supported yet.
- **SingleStore**: Its own database type, using the MySQL driver. Recon shows SingleStore's own version rather than the MySQL version it reports.
- **PostgreSQL**: Complete feature set with SSL/TLS
- **SQLite**: Local database file support with ability to create new databases
- **SQL Server**: SQL Server 2022 and newer, signing in with a SQL Server login. Windows and Microsoft Entra ID authentication aren't supported yet. Connect to a named instance on its port rather than by `host\INSTANCE`.
- **Redis / Valkey / KeyDB / Dragonfly**: Redis 6 and newer, and the servers compatible with it. Choose Redis as the driver; Recon detects which server it's connected to. Dragonfly doesn't report a key's encoding, or the memory used by small values.
- **MongoDB**: MongoDB 4.4 and newer, signing in with a user name and password (SCRAM). Through an SSH tunnel Recon talks to the one server you name, so use a replica set's primary to make changes. Connection strings can't go through a tunnel.

## Download & Installation

### macOS (Apple Silicon)

Download the latest release:

**[⬇️ Download Recon for macOS (Apple Silicon)](https://github.com/fylzero/recon/releases/latest/download/Recon-macos-arm64.dmg)**

Or install it with [Homebrew](https://brew.sh):

```sh
brew install fylzero/tap/recon
```

Recon updates itself, so Homebrew leaves upgrades to it. If Recon is already in Applications, add `--force` so Homebrew takes it over.

Current macOS builds are **Apple Silicon only**. Releases are signed with a Developer ID certificate and notarized by Apple.

### Windows (x64 and ARM64)

**[⬇️ Download Recon for Windows (x64)](https://github.com/fylzero/recon/releases/latest/download/Recon-windows-x64.exe)**

Run the installer. It installs Recon for your user account without asking for administrator rights, and **Help → Check for Updates…** keeps it current. On ARM PCs, like Snapdragon laptops, use [Recon-windows-arm64.exe](https://github.com/fylzero/recon/releases/latest/download/Recon-windows-arm64.exe) instead.

The installer is signed by RazorKode LLC. Right after a new release, Windows SmartScreen may still say **Windows protected your PC** until the release builds up downloads. If it does, click **More info**, then **Run anyway**.

Saved passwords go to Windows Credential Manager. SSH tunnels through a ProxyJump or ProxyCommand host use Windows' built-in OpenSSH client, which Windows 10 and 11 install by default, and password commands run in `cmd`.

### Linux (x64 and ARM64)

**[⬇️ Download Recon for Linux (AppImage, x64)](https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.AppImage)**

Pick one package. Each one updates itself from **Help → Check for Updates…**; the `.deb` and `.rpm` ask for your password to install the update.

| Package | Install |
| --- | --- |
| [AppImage](https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.AppImage) (any distro) | `chmod +x Recon-linux-x64.AppImage`, then run it |
| [.deb](https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.deb) (Debian, Ubuntu, Mint) | `sudo apt install ./Recon-linux-x64.deb` |
| [.rpm](https://github.com/fylzero/recon/releases/latest/download/Recon-linux-x64.rpm) (Fedora, RHEL, openSUSE) | `sudo dnf install ./Recon-linux-x64.rpm` |

Use the `arm64` files on ARM machines. Recon needs WebKitGTK 4.1, which the `.deb` and `.rpm` install for you and Ubuntu 22.04, Debian 12, Fedora 36, and newer include.

Saved passwords go to the Secret Service keyring, which GNOME Keyring and KDE Wallet both provide. On a desktop without one, turn off **Save password** and Recon asks for the password each time you connect.

SSH tunnels use `/usr/bin/ssh` and HTTPS certificate downloads use `/usr/bin/curl`, so install `openssh-client` and `curl` if your distro leaves them out.

## Screenshots

### Connection Dashboard

<p align="center">
  <img src="docs/screenshots/01-connections.png" alt="Connection dashboard with color-coded groups of MySQL, PostgreSQL, Redis, MongoDB, SingleStore, MariaDB, SQL Server, and SQLite connections" width="100%">
</p>

Organize database connections into color-coded groups, each labeled with its database type, and filter, collapse, or sort them. All credentials are stored securely in the macOS Keychain, Windows Credential Manager, or the Linux system keyring.

### Table Browser

<p align="center">
  <img src="docs/screenshots/02-table-browser.png" alt="Table browser showing customers filtered to October sign-ups" width="100%">
</p>

Browse table data with filtering, sorting, and inline editing. The visual filter builder supports complex conditions without writing SQL.

### Query Editor

<p align="center">
  <img src="docs/screenshots/03-query-editor.png" alt="Query editor with syntax highlighting and results" width="100%">
</p>

Write and execute SQL queries with syntax highlighting, execution time tracking, and result previews.

### Schema Diagram

<p align="center">
  <img src="docs/screenshots/04-schema-diagram.png" alt="Schema diagram showing table relationships" width="100%">
</p>

Visualize table relationships with automatic foreign key detection, polymorphic relationship support, and missing foreign key suggestions.

### Table Structure

<p align="center">
  <img src="docs/screenshots/05-table-structure.png" alt="Table structure with columns, indexes, and foreign keys" width="100%">
</p>

Inspect and modify table structure including columns, data types, indexes, and foreign key constraints.

### Demo

<p align="center">
  <img src="docs/demo.gif" alt="Recon demo showing navigation and features" width="100%">
</p>

## Development

Recon is built with [Tauri](https://v2.tauri.app/)—a Vue.js frontend with a Rust native backend. To build and run from source, you'll need **Bun**, **Rust**, and a C toolchain: **Xcode Command Line Tools** on macOS, the **Visual Studio Build Tools** on Windows, or the **WebKitGTK** development packages on Linux.

### Prerequisites

#### 1. Clone the repository

```bash
git clone https://github.com/fylzero/recon.git
cd recon
```

#### 2. Native build tools

**macOS:** Xcode Command Line Tools provide the C/C++ compiler that Rust uses.

```bash
xcode-select --install
```

If they're already installed, confirm with:

```bash
xcode-select -p
```

**Linux:** install a compiler, WebKitGTK, and the D-Bus headers the keyring uses. On Debian or Ubuntu:

```bash
sudo apt install build-essential curl libwebkit2gtk-4.1-dev libxdo-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev libdbus-1-dev pkg-config
```

For Fedora, Arch, and other distros, see [Tauri's Linux prerequisites](https://v2.tauri.app/start/prerequisites/#linux) and add the D-Bus development package (`dbus-devel` on Fedora, `dbus` on Arch).

**Windows:** install the [Build Tools for Visual Studio](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload. See [Tauri's Windows prerequisites](https://v2.tauri.app/start/prerequisites/#windows) for details. WebView2 already comes with Windows 10 and 11.

#### 3. Bun

Install using the official script from [bun.sh](https://bun.sh/):

```bash
curl -fsSL https://bun.sh/install | bash
bun --version
```

On Windows, run `powershell -c "irm bun.sh/install.ps1 | iex"` instead.

#### 4. Rust

Tauri compiles the native app with `cargo`. Install the official toolchain with [rustup](https://www.rust-lang.org/tools/install):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run `rustup-init.exe` from the same page and keep the default MSVC toolchain.

Accept the defaults, then **open a new terminal** and confirm:

```bash
cargo --version
```

`bun run tauri dev` already prepends `$HOME/.cargo/bin` to `PATH`.

### Running in development

```bash
bun install
bun run tauri dev
```

On Windows, run `bunx tauri dev` instead. The `tauri` script sets `PATH` the Unix way, which doesn't work there.

This command:

1. Starts Vite on `http://localhost:1420` for the Vue UI
2. Compiles the Rust/Tauri backend
3. Opens the native Recon window with hot-reload enabled

**Note**: The **first** `tauri dev` (or `tauri build`) downloads crates and compiles from scratch, including the MySQL, PostgreSQL, SQLite, and SQL Server drivers. This often takes several minutes. Subsequent runs are much faster.

| Database | Connection details |
| --- | --- |
| MySQL / MariaDB / SingleStore | Host, port (3306), user, authentication (password, no password, AWS IAM, or password command), database, SSL mode |
| PostgreSQL | Host, port (5432), user, authentication (password, no password, AWS IAM, or password command), database, SSL mode |
| SQLite | A database file on disk (Recon can create a new one) |

### Building a release

Build a production app bundle:

```bash
bun run tauri build
```

On macOS, the build produces:

| Artifact | Path |
| --- | --- |
| App bundle | `src-tauri/target/release/bundle/macos/Recon.app` |
| Disk image | `src-tauri/target/release/bundle/dmg/Recon_<version>_aarch64.dmg` |

Local builds are ad-hoc signed unless an Apple identity is supplied, so macOS Gatekeeper may warn that the app is unidentified. Right-click the app, choose **Open**, then confirm.

On Linux, the build produces:

| Artifact | Path |
| --- | --- |
| AppImage | `src-tauri/target/release/bundle/appimage/Recon_<version>_amd64.AppImage` |
| Debian package | `src-tauri/target/release/bundle/deb/Recon_<version>_amd64.deb` |
| RPM package | `src-tauri/target/release/bundle/rpm/Recon-<version>-1.x86_64.rpm` |

On Windows, `bunx tauri build` produces:

| Artifact | Path |
| --- | --- |
| Installer | `src-tauri/target/release/bundle/nsis/Recon_<version>_x64-setup.exe` |
| MSI package | `src-tauri/target/release/bundle/msi/Recon_<version>_x64_en-US.msi` |

### Running tests

The Rust backend includes unit tests:

```bash
cd src-tauri
cargo test
```

Type checking for the Vue frontend:

```bash
bunx vue-tsc --noEmit
```

### Troubleshooting

**`failed to run 'cargo metadata' ... No such file or directory (os error 2)`**  
Rust is not installed. Run step 4, open a new terminal, and confirm `command -v cargo` prints `/Users/<you>/.cargo/bin/cargo`.

**`xcrun: error: invalid active developer path`**  
Xcode Command Line Tools are missing or stale. Run `xcode-select --install`.

**`The system library 'webkit2gtk-4.1' required by crate 'webkit2gtk-sys' was not found`** (Linux)  
The WebKitGTK development package is missing. Install the Linux packages from step 2.

**`Could not save the password to the system keyring`** (Linux)  
No Secret Service is running. Install and unlock GNOME Keyring or KDE Wallet, or turn off **Save password** so Recon asks each time.

**Frontend only (browser, no native APIs)**  
`bun run dev` serves the Vue app at `http://localhost:1420`. Database connections, dialogs, and other Tauri APIs require `bun run tauri dev`.

## Publishing signed releases

Pushing a `v*` tag runs the Release workflow. It builds and notarizes the macOS app first, then builds the Linux x64 and ARM64 packages, then the Windows x64 and ARM64 installers, and adds them all to the same GitHub release.

See [macOS release setup](docs/macos-releases.md) for Apple Developer enrollment, repository secrets, and the code signing and notarization process, [Linux releases](docs/linux-releases.md) for the Linux packages and how they update, and [Windows releases](docs/windows-releases.md) for the Windows installers and code signing.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for code style, required checks, and how to submit issues and pull requests.

## License

MIT License - see [LICENSE](LICENSE) for details.

Copyright (c) 2026 RazorKode LLC
