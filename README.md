# Codexion - Live

Codexion Live Bridge tool (Rust)


## Description

This project is a Rust tool built specifically to assist the **Live Mode** of the [Codexion Visualizer](https://github.com/0xS4cha/codexion_visualizer). It has been created as part of the 42 curriculum (Codexion - Live Visualizer - 42 CC) to act as a bridge: reading real-time data from standard input and broadcasting it via WebSockets, allowing the visualizer to render live updates seamlessly.

## Instruction

The Codexion Live Bridge can be built locally with a standard Rust (Cargo) toolchain or using the provided Makefile.

```bash
make
```

Then run it:

```bash
make run
```

## Usage

### Local Development

```bash
make debug
make run
# or simply
make cargo-run
```

### Build

```bash
make release
```

### Formatting & Linting

```bash
make fmt
make lint
```

### Data Input

**Let the bridge run your program (recommended)**: the command, exit code and crashes are sent to the visualizer, and you can rerun the program from the visualizer or by pressing Enter in the terminal:

```bash
./codexion_live -- ./codexion 4 800 200 200 200 5 0 fifo
```

**Or pipe any output into it**:

- read from a live log file: `tail -f logs.txt | ./codexion_live`
- run another program and pipe output: `./my_program | ./codexion_live`
- several runs in a row: `while true; do ./codexion 4 800 200 200 200 5 0 fifo; done | ./codexion_live --auto-reset`

### Options

| Option | Default | Description |
| --- | --- | --- |
| `-p, --port` (`PORT`) | `8080` | WebSocket port |
| `--host` (`HOST`) | `127.0.0.1` | Interface to listen on |
| `-m, --max-history` | `10000` | Lines kept and replayed to new clients |
| `--auto-reset` | off | Start a new session when a timestamp goes backwards |
| `-q, --quiet` | off | Do not echo log lines to stdout |
| `--no-update-check` | off | Skip the GitHub release check |

## Protocol

Every WebSocket frame is a JSON object:

| `type` | Payload | Meaning |
| --- | --- | --- |
| `meta` | `version`, `command`, `exec` | Sent first: bridge version and the command when it runs the program |
| `lines` | `lines: string[]` | New log lines (batched every 50 ms) |
| `reset` | – | A new run starts, clear the current log |
| `eof` | `code`, `signal` | The program (or stdin) ended |

Clients may send `{"type":"rerun"}` to restart the program in exec mode. New clients receive a snapshot (`meta`, buffered `lines`, `eof`), and slow clients are resynchronized automatically instead of being disconnected.

## Features

- **Real-time broadcasting** (WebSocket server using tokio-tungstenite)
- **Exec mode** with rerun, exit code and signal reporting
- **Multi-client support** with snapshot + live updates, no duplicated or missing lines
- **History buffering** (replays previous lines to new connections)
- **Sessions** (`reset` on rerun or with `--auto-reset`)
- **Keep-alive pings** and graceful handling of slow clients

## Tests

```bash
make test
make lint
```

## Feedback

If you have feedback, open an issue or contact the author.
