# Security policy

## Reporting a vulnerability

Please don't open a public issue. Report it privately through GitHub instead: in the repository's **Security** tab, choose **Report a vulnerability**.

Include what an attacker could do, the steps to reproduce it, and the version or commit you tested. You should get an answer within a week.

## Supported versions

Only the latest release gets fixes.

## Scope

In scope: the `codexion_live` binary and its WebSocket server, for example a crash or memory exhaustion caused by a client, or a client running anything other than the configured command.

Out of scope: what happens when you expose the bridge with `--host 0.0.0.0` on an untrusted network (it has no authentication by design, see [docs/usage.md](docs/usage.md#listening-on-the-network)), the program you run with it, and the [visualizer](https://github.com/0xS4cha/codexion_visualizer), which has its own repository.
