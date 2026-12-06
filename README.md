# Terminal Ghost

A local-first shell activity logging prototype built by Team Phantom for a hackathon. It explores how command context can be preserved beyond ordinary shell history.

## Implemented

- A Bash DEBUG trap in `ghost.zsh` captures the command, working directory and UTC timestamp.
- A Rust daemon receives newline-delimited JSON over a Unix domain socket.
- Tokio handles incoming connections asynchronously.
- SQLite stores command records through parameterized SQL statements.

```text
Bash hook -> Unix socket (/tmp/ghostd.sock)
          -> Rust / Tokio daemon -> SQLite (ghost_memory.db)
```

## Run locally

Requirements: Linux or another compatible Unix environment, a Rust toolchain supporting edition 2024, Cargo, Bash and a netcat implementation supporting Unix sockets.

```bash
cargo run
```

With the daemon running, a separate test terminal can send a sample record without enabling the capture hook:

```bash
printf '%s\n' '{"command":"echo hello","cwd":"/tmp","timestamp":"2026-01-01T00:00:00Z"}' | nc -U /tmp/ghostd.sock
```

The supplied `ghost.zsh` file currently contains Bash-specific logic despite its extension. Review it before sourcing it in a disposable Bash session.

## Project structure

- `src/main.rs`: socket server and SQLite persistence.
- `ghost.zsh`: experimental shell capture hook.
- `Cargo.toml`: Rust dependencies.

## Status and limitations

Semantic search, local LLM integration, environment replay and proactive mistake detection are planned concepts, not implemented features. The prototype has not established latency or privacy guarantees. Raw shell commands may contain credentials or private paths; do not enable capture for sensitive workflows or publish generated databases. The current hook's JSON escaping and socket access controls require further work.
