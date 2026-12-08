# Usage

The bridge reads log lines from one source and broadcasts them to every connected WebSocket client. The source is either a program it runs (exec mode) or its standard input (pipe mode).

## Exec mode (recommended)

```bash
./codexion_live [OPTIONS] -- <program> [args...]
```

- The program's stdout is streamed; its stderr goes to your terminal unchanged.
- The program's stdin is closed (`/dev/null`).
- When it ends, the exit code, or the signal that killed it, is sent to clients as an `eof` message. A program that cannot be started reports exit code `127`.
- **Rerun**: press Enter in the terminal, or send `{"type":"rerun"}` from a client (the visualizer's Rerun button). A running program is killed and started again; every run starts a new session.

## Pipe mode

Without a command, the bridge reads standard input:

```bash
./codexion 4 800 200 200 200 5 0 fifo | ./codexion_live
tail -f logs.txt | ./codexion_live
```

When stdin ends, clients receive `eof` with no code. Rerun is not available in this mode.

To stream several runs in a row, use `--auto-reset`: when the leading timestamp of a line is smaller than the previous one, the bridge starts a new session.

```bash
while true; do ./codexion 4 800 200 200 200 5 0 fifo; done | ./codexion_live --auto-reset
```

If you start the bridge in a terminal with neither a pipe nor a command, it warns you and waits for typed input.

## Options

| Option | Env | Default | Description |
| ------ | --- | ------- | ----------- |
| `-p, --port <PORT>` | `PORT` | `8080` | WebSocket port |
| `--host <HOST>` | `HOST` | `127.0.0.1` | Interface to listen on |
| `-m, --max-history <N>` | | `10000` | Lines kept and replayed to new clients (minimum 1) |
| `--auto-reset` | | off | New session when a timestamp goes backwards |
| `-q, --quiet` | | off | Do not echo log lines to stdout |
| `--no-update-check` | | off | Skip the GitHub release check |
| `-h, --help` / `-V, --version` | | | Help and version |

Log lines are echoed to stdout unless `--quiet`; the bridge's own messages go to stderr.

## Listening on the network

The default `127.0.0.1` only accepts local connections. `--host 0.0.0.0` exposes the bridge to your network: there is no authentication, and any client can read the log and, in exec mode, trigger a rerun of your program. Only do this on a network you trust.

## Sessions

A session is one run of the program. A new session starts:

- on every run in exec mode (first run and each rerun),
- in pipe mode with `--auto-reset`, when a timestamp goes backwards.

At the start of a session the bridge clears its history and sends `reset` to clients.

## Troubleshooting

| Message | Cause |
| ------- | ----- |
| `Could not listen on 127.0.0.1:8080` | Another bridge or program uses the port. Stop it or pass `--port`. |
| `Failed to start ./codexion` | The path is wrong or the file isn't executable. |
| `Client too slow … resynchronizing` | A client fell behind; it receives `reset` and a fresh snapshot. See [Architecture](architecture.md#slow-clients). |
