# qread

**qread** is a small, cross-platform command-line tool that reads an image, finds one or more QR codes in it, and prints the decoded payloads.

Built for the “scan this screenshot / photo and give me the link” workflow — fast, zero-runtime, single binary.

## Features

- **Multi-QR detection** — finds and decodes every QR code in an image
- **Plain, consistent output** — one line per code, always the same shape:

  ```text
  QR 1 - https://example.com
  QR 2 - wifi-setup-payload
  ```

- **Clipboard** — when **exactly one** QR is found, its payload is copied to the system clipboard (Linux X11/Wayland, macOS, Windows)
- **JSON mode** — machine-readable output for scripts
- **Optional metadata** — QR version, ECC level, and bounding box corners
- **Colored TTY output** — respects `NO_COLOR` and `--no-color`
- **Cross-platform** — Linux, macOS, and Windows via a pure-Rust stack

## Install

### From source

Requires a recent [Rust](https://rustup.rs/) toolchain.

```bash
git clone https://github.com/allanjorch/qread.git
cd qread
cargo install --path .
```

Or just run it in place:

```bash
cargo run --release -- path/to/image.png
```

## Usage

```bash
qread <image>
qread --json photo.jpg
qread --meta --bounds multi.png
qread --no-color shot.webp
```

### Options

| Flag | Description |
| --- | --- |
| `-j`, `--json` | Emit JSON instead of plain text |
| `-m`, `--meta` | Include QR version and ECC level |
| `-b`, `--bounds` | Include corner coordinates of each code |
| `--no-color` | Disable ANSI colors (also honors `NO_COLOR`) |
| `-h`, `--help` | Help |
| `-V`, `--version` | Version |

### Exit codes

| Code | Meaning |
| --- | --- |
| `0` | At least one QR code decoded |
| `1` | No QR codes found |
| `2` | Error (missing file, unreadable image, …) |

### Examples

```bash
# Single code — also copies payload to the clipboard
$ qread fixtures/single.png
QR 1 - hello from qread
(copied to clipboard)

# Multiple codes — no clipboard copy
$ qread fixtures/multi.png
QR 1 - ALPHA
QR 2 - BETA

# Scripting
$ qread --json fixtures/single.png
[
  {
    "data": "hello from qread",
    "version": 1,
    "ecc_level": 1,
    "bounds": [[32, 32], [208, 32], [208, 208], [32, 208]]
  }
]
```

Sample images live in [`fixtures/`](fixtures/).

## How it works

| Piece | Crate |
| --- | --- |
| CLI parsing | [`clap`](https://crates.io/crates/clap) |
| Image load (PNG, JPEG, WebP, …) | [`image`](https://crates.io/crates/image) |
| QR detect + decode | [`rqrr`](https://crates.io/crates/rqrr) |
| Clipboard | [`arboard`](https://crates.io/crates/arboard) |
| Colors | [`owo-colors`](https://crates.io/crates/owo-colors) |
| JSON | [`serde`](https://crates.io/crates/serde) / [`serde_json`](https://crates.io/crates/serde_json) |

Decode logic is library-friendly in `qread` (`decode_path` / `decode_image`) so the binary stays a thin CLI over the core.

## Development

```bash
cargo test
cargo run -- fixtures/single.png
cargo run -- fixtures/multi.png
```

## License

MIT

---

Made with care by **Allan Kristensen**, with implementation help from **Grok** ([xAI](https://x.ai)).
