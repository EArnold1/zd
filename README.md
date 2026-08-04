# zd

A small CLI for launching the Zed IDE with a path.

## Description

`zd` is a simple command-line tool that opens a file or directory in Zed from the terminal. It is especially useful when you want to quickly open a project path in the Zed editor.

## Installation

From the project root, install it with:

```bash
cargo install --path .
```

## Usage

Run the CLI with a file or directory path:

```bash
zd /path/to/file-or-folder
```

Example:

```bash
zd ./src
```

## Requirements

- macOS, Linux, or Windows
- Zed installed and registered as:
  - `open -a Zed` on macOS
  - `zed <path>` on Linux, with `gtk-launch dev.zed.Zed <path>` as a fallback
  - `cmd /C start "" Zed` on Windows

## Notes

This tool uses the OS launcher (`open` on macOS, `zed`/`gtk-launch` on Linux, and `start` on Windows) to open Zed and then pass the requested path.
