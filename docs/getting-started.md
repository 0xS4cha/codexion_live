# Getting started

## Install

### Prebuilt binary (Linux x86-64)

Each [release](https://github.com/0xS4cha/codexion_live/releases) has a `codexion_live` binary for Linux x86-64.

```bash
curl -LO https://github.com/0xS4cha/codexion_live/releases/latest/download/codexion_live
chmod +x codexion_live
```

### From source

You need a stable Rust toolchain (Cargo) and `make`.

```bash
git clone https://github.com/0xS4cha/codexion_live.git
cd codexion_live
make
```

`make` builds in release mode and copies the binary to `./codexion_live`.

## First run

Start the bridge with your program after `--`:

```bash
./codexion_live -- ./codexion 4 800 200 200 200 5 0 fifo
```

The bridge listens on `ws://127.0.0.1:8080`. Open the [Codexion Visualizer](https://codexion-visualizer.sacha-dev.me/) in Live Mode and connect it to this address.

When the program ends, press Enter in the terminal (or click Rerun in the visualizer) to run it again. Stop the bridge with Ctrl+C.

See [Usage](usage.md) for pipe mode and every option.

## Make targets

| Command | What it does |
| ------- | ------------ |
| `make` / `make release` | Release build, copied to `./codexion_live` |
| `make debug` | Debug build, copied to `./codexion_live` |
| `make run` | Runs `./codexion_live` (reads stdin) |
| `make cargo-run` | `cargo run` |
| `make test` | Runs the tests |
| `make fmt` | Formats the code |
| `make lint` | Clippy on all targets, warnings as errors |
| `make check` | Format check, lint and tests: what CI runs |
| `make clean` | Removes `target/` and `./codexion_live` |

## Update check

At startup the bridge asks the GitHub API for the latest release (5 second timeout) and prints a warning if a newer version exists. Nothing else is sent. Disable it with `--no-update-check`.
