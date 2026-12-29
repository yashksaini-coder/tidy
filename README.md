**`tidy`** — a small CLI tool that cleans up a messy folder (like `~/Downloads`) by sorting files into subfolders based on their extension.

It's a great toy Rust project because it's immediately useful, needs zero external APIs, and teaches you the core building blocks of Rust CLIs in an afternoon.

### Core features (v1)
* **Extension mapping:** Move `.jpg`/`.png` into `Images/`, `.pdf`/`.docx` into `Documents/`, `.zip`/`.tar.gz` into `Archives/`, etc.
* **Dry-run mode (`--dry-run`):** Print what *would* move without actually touching any files.
* **Custom target path:** Pass a directory argument (`tidy ~/Desktop`), defaulting to the current folder.

### What you'll learn
* **CLI argument parsing** using `clap` (with derive macros).
* **Filesystem operations** with `std::fs` (`read_dir`, `create_dir_all`, `rename`) and `std::path::Path`.
* **Error handling** using `Result` and `?` (or `anyhow` for quick ergonomics).
* **Pattern matching** to cleanly map extensions to destination folders.

### Fun stretch goals (if you want to keep going)
1. **Undo log:** Save every move to a local `.tidy_log.json` (with `serde_json`) so `tidy --undo` puts everything back.
2. **Name collision safety:** Rename `report.pdf` to `report (1).pdf` instead of overwriting an existing file.
3. **Config file:** Read custom folder rules from a `tidy.toml` file using the `toml` crate.
