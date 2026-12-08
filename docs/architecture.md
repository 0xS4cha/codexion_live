# Architecture

A single Tokio binary. One task reads the source, a shared hub keeps the current session, and one task per client sends it over WebSocket.

```
 program stdout ─┐                                  ┌─> client task ──> WebSocket
   (exec mode)   ├─> source::pump ──> Hub ──────────┼─> client task ──> WebSocket
 stdin ──────────┘   (batches lines)  history +     └─> client task ──> WebSocket
   (pipe mode)                        broadcast           │
        ▲                                                 │ {"type":"rerun"}
        └──────────── rerun channel <── Enter key ◄───────┘
```

## Modules

| File | Role |
| ---- | ---- |
| `src/main.rs` | Parses options, binds the listener, starts the source and the server, stops on Ctrl+C |
| `src/cli.rs` | Command-line options (clap) |
| `src/source.rs` | Reading lines: `pump` (batching, echo, auto-reset), `run_stdin`, `run_exec` (spawn, rerun, exit status), Enter-key rerun |
| `src/hub.rs` | Session state (`meta`, bounded history, `eof`) and the broadcast channel |
| `src/server.rs` | Accepts connections, sends the snapshot then live frames, handles `rerun`, pings, resync |
| `src/protocol.rs` | JSON messages (`ServerMessage`, `ClientMessage`) and timestamp parsing |
| `src/update.rs` | Startup check against the latest GitHub release |

## Hub

`Hub` holds a `Mutex<State>` and a `tokio::sync::broadcast` channel of capacity 1024. Each message is serialized once and shared as `Arc<String>`.

Every write (`set_meta`, `push_lines`, `reset`, `finish`) updates the state and broadcasts while holding the lock. `subscribe` builds the snapshot and creates the receiver under the same lock. A new client therefore sees each line exactly once: either in the snapshot or on the channel.

History is a `VecDeque` capped at `--max-history`; the oldest lines are dropped first.

## Batching

`pump` reads lines and pushes them to the hub every 50 ms (`FLUSH_INTERVAL`) or when 512 lines are waiting (`MAX_BATCH`). This keeps the number of frames low when a program prints thousands of lines quickly.

With `--auto-reset`, a line whose leading integer is smaller than the previous one flushes the pending batch, then calls `reset`.

## Exec mode

`run_exec` loops: reset the hub, spawn the program (stdout piped, stderr inherited, `kill_on_drop`), then wait for either the end of its output or a rerun request. On rerun it kills the child and starts over. On exit it records the code or signal with `finish` and waits for the next rerun.

Rerun requests go through an `mpsc` channel of capacity 1 with `try_send`, so repeated clicks collapse into one restart.

## Slow clients

When a client's receiver lags behind the broadcast buffer, Tokio reports `Lagged`. The client task subscribes again, sends `reset` and the fresh snapshot, and continues. A slow client is never disconnected, and the source is never blocked by it.
