# Codexion Live

A small Rust bridge that streams a running Codexion program's log to the [Codexion Visualizer](https://github.com/0xS4cha/codexion_visualizer) over WebSocket.

[![ci](https://github.com/0xS4cha/codexion_live/actions/workflows/ci.yml/badge.svg)](https://github.com/0xS4cha/codexion_live/actions/workflows/ci.yml)
[![release](https://img.shields.io/github/v/release/0xS4cha/codexion_live)](https://github.com/0xS4cha/codexion_live/releases)
[![license](https://img.shields.io/github/license/0xS4cha/codexion_live)](LICENSE)

It runs your program (or reads its output from a pipe), and sends each log line to every connected client as it is printed. The visualizer's Live Mode uses it to draw the simulation while it runs. Built for the Codexion project of the 42 curriculum.

```
./codexion ... ──stdout──> codexion_live ──ws://127.0.0.1:8080──> visualizer (Live Mode)
```

## Features

- **Exec mode**: runs your program, reports its exit code or the signal that killed it, and reruns it on Enter or from the visualizer.
- **Pipe mode**: reads any stdin, with `--auto-reset` to split several runs into sessions.
- **Late joiners catch up**: new clients get the buffered history, with no missing or duplicated lines.
- **Slow clients are resynchronized**, never disconnected, and never slow down the program.
- **Simple JSON protocol**, documented for anyone writing another client.

## Quick start

```bash
make                                                     # builds ./codexion_live
./codexion_live -- ./codexion 4 800 200 200 200 5 0 fifo
```

Then open the visualizer in Live Mode on `ws://127.0.0.1:8080`. A prebuilt Linux x86-64 binary is attached to each [release](https://github.com/0xS4cha/codexion_live/releases).

Pipe mode works too:

```bash
./codexion 4 800 200 200 200 5 0 fifo | ./codexion_live
```

## Documentation

| Guide | |
| ----- | - |
| [Getting started](docs/getting-started.md) | Install, build, first run, make targets |
| [Usage](docs/usage.md) | Exec and pipe modes, all options, sessions, troubleshooting |
| [Protocol](docs/protocol.md) | WebSocket messages for client authors |
| [Architecture](docs/architecture.md) | Modules and data flow, for contributors |

## Built with

[Tokio](https://tokio.rs), [tokio-tungstenite](https://github.com/snapview/tokio-tungstenite), [clap](https://github.com/clap-rs/clap), [serde](https://serde.rs), [reqwest](https://github.com/seanmonstar/reqwest).

## Contributing

Issues and pull requests are welcome: see [CONTRIBUTING](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). Report security issues privately as described in [SECURITY](SECURITY.md).

## License

[MIT](LICENSE)
