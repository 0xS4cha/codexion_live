# Protocol

Clients connect with a plain WebSocket to `ws://<host>:<port>` (default `ws://127.0.0.1:8080`). Any path is accepted. Every text frame is a JSON object with a `type` field.

## Server to client

| `type` | Fields | Meaning |
| ------ | ------ | ------- |
| `meta` | `version: string`, `command: string \| null`, `exec: bool` | Bridge version. In exec mode, `exec` is `true` and `command` is the program and its arguments joined by spaces. |
| `lines` | `lines: string[]` | New log lines, in order. |
| `reset` | – | A new session starts: clear the current log. |
| `eof` | `code: int \| null`, `signal: int \| null` | The program or stdin ended. In pipe mode both are `null`. |

Examples:

```json
{"type":"meta","version":"1.3.0","command":"./codexion 4 800 200 200 200 5 0 fifo","exec":true}
{"type":"lines","lines":["0 1 has taken a dongle","0 1 is compiling"]}
{"type":"reset"}
{"type":"eof","code":0,"signal":null}
```

Lines are batched: the bridge flushes every 50 ms, or as soon as 512 lines are waiting.

The server also sends a WebSocket ping every 30 seconds.

## On connect

A new client first receives a snapshot of the current session, then live messages:

1. `meta`
2. one `lines` message with the buffered history (up to `--max-history` lines), if any
3. `eof`, if the current run has already ended

The snapshot and the subscription are taken together, so no line is missing or sent twice.

## Client to server

| Message | Effect |
| ------- | ------ |
| `{"type":"rerun"}` | Exec mode: kill the program if it runs and start it again. Pipe mode: ignored, with a warning in the bridge's log. |

Other messages are ignored.

## Slow clients

If a client falls behind by more than 1024 messages, it receives `reset` followed by a new snapshot instead of being disconnected. Treat `reset` the same way in both cases: clear and continue.
