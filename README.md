# `go` — Fast Directory & URL Shortcut CLI for Windows PowerShell

Ever wanted to **go** to a file location, URL you commonly visit but do not want to click a bunch? You can just **Go** there!

Go is a lightweight, zero-dependency command-line bookmark manager for Windows PowerShell. Map short keywords to frequently used folders and URLs, jump between directories instantly, and open projects in VS Code or File Explorer from anywhere in your terminal.

Built with a **Rust** core (`go-core.exe`) for instant lookups and config management, paired with a **PowerShell** wrapper (`go.ps1`) for native shell integration.

---

## Features

- **Instant Directory Jumping:** Type `go <keyword>` from any path to `cd` directly into saved folders.
- **Quick URL Launching:** Save web links and launch them in your default browser (`go github`).
- **Editor & Explorer Actions:** Open any saved project directly in VS Code (`go code <keyword>`) or File Explorer (`go open <keyword>`).
- **Zero-Friction Management:** Add, update, remove, and list shortcuts right from the terminal—including `.` expansion for your current directory.
- **Zero External Dependencies:** Pure Rust standard library (`std`) binary (~150 KB) paired with a plain-text `shortcuts.txt` store.

---

## Demo & Usage

### Managing Shortcuts
```powershell
# Save your current working directory under the keyword "work"
go add work .

# Save a specific folder path
go add cli D:\go-cli

# Save a URL
go add github https://github.com

# List all saved shortcuts
go list

# Remove a shortcut
go remove work
```

### Navigating & Opening Targets
```powershell
# Change terminal directory to D:\go-cli
go cli

# Open D:\go-cli in VS Code
go code cli

# Open D:\go-cli in Windows File Explorer
go open cli

# Open https://github.com in your default browser
go github
```

---

## Installation (Windows PowerShell)

### Option 1: Quick Install (Pre-built Release)
1. Download the latest release ZIP (containing `go-core.exe`, `go.ps1`, and `install.ps1`) from the **Releases** page and extract it.
2. Open PowerShell inside the extracted folder and run the installer:
   ```powershell
   .\install.ps1
   ```
   *(If Windows blocks script execution, run `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` first.)*
3. Restart PowerShell and verify:
   ```powershell
   go add home $HOME
   go list
   ```

### Option 2: Build from Source (Using Docker)
If you don't have the Rust Windows toolchain installed locally, you can cross-compile `go-core.exe` using Docker:

```powershell
# 1. Build the Windows cross-compiler image once
docker build -t rust-win .

# 2. Compile the release binary
docker run --rm -v "${PWD}:/app" rust-win cargo build --release --target x86_64-pc-windows-gnu

# 3. Copy the compiled binary next to install.ps1 and run the installer
Copy-Item .\target\x86_64-pc-windows-gnu\release\go-core.exe .\go-core.exe
.\install.ps1
```

---

## Architecture

Windows does not allow a child `.exe` process to modify the working directory of its parent PowerShell session. To solve this cleanly, `go` splits responsibilities across two layers:

```text
User types:  go code cli
                 │
                 ▼
┌─────────────────────────────────┐
│  PowerShell Wrapper (go.ps1)    │  1. Intercepts command in PowerShell $PROFILE
│  - Handles `Set-Location` (cd)  │  2. Calls `go-core.exe cli`
│  - Launches URLs / VS Code      │  4. Executes `code D:\go-cli` in parent shell
└────────────────┬────────────────┘
                 │ stdout: "D:\go-cli"
                 ▼
┌─────────────────────────────────┐
│  Rust Core (go-core.exe)        │  3. Reads `shortcuts.txt` next to executable,
│  - Fast config parsing & I/O    │     resolves key, and prints clean path to stdout
│  - Handles add / remove / list  │     (status/errors go to stderr)
└─────────────────────────────────┘
```

### Project Structure
```text
├── src/
│   └── main.rs        # Rust CLI engine (lookup, add, remove, list)
├── Cargo.toml         # Rust package manifest (zero external crates)
├── Dockerfile         # Linux-to-Windows (mingw-w64) cross-compilation image
├── go.ps1             # PowerShell wrapper function loaded via $PROFILE
├── install.ps1        # Automated installer (sets up $HOME\bin, PATH, and $PROFILE)
└── README.md
```

### Configuration Format
Shortcuts are stored in a plain-text `shortcuts.txt` file automatically created in the same directory as `go-core.exe` (e.g., `$HOME\bin\shortcuts.txt`):

```text
cli=D:\go-cli
docs=C:\Users\Public\Documents
github=https://github.com
```

---

## Note on Go Language Collision
If you have the Go programming language (`go.exe`) installed on your machine, the PowerShell `go` function takes precedence in interactive shells. To invoke the Go compiler directly when needed, use `go.exe` (e.g., `go.exe run main.go`) or rename the wrapper function in `go.ps1` (for example, to `g` or `jump`).
