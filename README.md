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

- macOS
- Zed installed and available as `Zed` on your system

## Notes

This tool uses the `open -a Zed` command under the hood to launch Zed.
