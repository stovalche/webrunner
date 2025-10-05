## Overview

**Webrunner** is a lightweight and minimal WebView runner built with Rust and [`wry`](https://github.com/tauri-apps/wry).
It is designed as a simple and fast way to open local or remote web content in a clean native window. 

- A **lightweight UI previewer** for frontend development.  
- A **debugging tool** for any kind of web projects.  
- A **shortcut launcher** for frequently accessed web apps.  
- A **terminal-friendly web viewer**, free from visual clutter.

---

## Features

* **Minimal UI** — no decorations, address bar, or anything ui except the web itself.
* **Flexible source loading**:
  * Automatically detects and opens:
    * URLs starting with `http://`, `https://`, or `file://`
    * Local files or directories (`index.html` is used if a directory is detected)
    * Falls back to `http://localhost:3000` if no argument is given.
* **Built-in devtools** — provides inspect element
* **Auto-clean layout** — removes margins and scrollbars from the document.
* **Keyboard shortcuts** for reload and exit.
* **Resizable window** (default size: `800×600`).

---

## Installation

Webrunner is a standard Rust package and can be easily built and run using Cargo.

1.  **Prerequisites:** Ensure you have the Rust toolchain installed.
2.  **Clone the Repository:**
    ```bash
    git clone https://github.com/stovalche/webrunner.git
    cd webrunner
    ```
3.  **Build:**
    ```bash
    cargo build --release
    cp ./target/release/webrunner /your/env/path
    ```
    *(Note: Using `--release` is recommended for better performance.)*

---

## Usage

You can run Webrunner by passing a URL or a file path as a command-line argument.

| Command | Description |
| :--- | :--- |
| `webrunner` | Defaults to opening **`http://localhost:3000`** |
| `webrunner https://google.com` | Opens a **remote URL** |
| `webrunner ./path/to/my/file.html` | Opens a **local HTML file** |
| `webrunner ./my-project-folder` | Opens **`./my-project-folder/index.html`** |
| `webrunner ./`                  | Will look for index.html in ./ |
---

## Keymaps

| Key / Combination | Action              |
|-------------------|---------------------|
| `Right Click`     | Menu (Inc. Inspect) |
| `F5`              | Reload the page     |
| `Ctrl + R`        | Reload the page     |
| `Alt + Arrow Right`     | Next Page           |
| `Alt + Arrow Left`      | Previous page       |
| `Esc`             | Exit                |

---

### Run directly
```bash
cargo run -- [URL or path]
```

To quickly test your running development server:

```bash
cargo run
#Default: Launches http://localhost:3000
```
