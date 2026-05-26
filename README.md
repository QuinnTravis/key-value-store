# Key-Value-Store
# 🗄️ Locker Room — A Rust Key-Value Store

A simple in-memory key-value store built in Rust, evolving from a single-process CLI tool to a networked TCP client-server application.

---

## Overview

**Locker Room** lets you assign numeric IDs to named entries, look them up, and remove them — all through a straightforward command interface. Think of it as a locker system: each name gets a locker number.

The project was built in two phases:

| Phase | Description |
|-------|-------------|
| **Phase 1** | Standalone CLI app (`main.rs`) |
| **Phase 2** | Networked TCP server + client (`server.rs` / `client.rs`) |

---

## Commands

All three commands work the same way in both phases:

| Command | Syntax | Description |
|---------|--------|-------------|
| `SET` | `SET <name> <number>` | Assigns a locker number to a name |
| `GET` | `GET <name>` | Looks up the locker number for a name |
| `DELETE` | `DELETE <name>` | Removes a name from the locker room |

**Examples:**
```
SET alice 42
GET alice
DELETE alice
```

---

## Phase 1 — CLI (`main.rs`)

A single-process app that runs an interactive command loop in your terminal.

### Run

```bash
cargo run
```

### How it works

- Starts an infinite loop reading from stdin
- Parses each line into a `SET`, `GET`, or `DELETE` command
- Operates on an in-memory `HashMap<String, u32>`
- Prints results directly to stdout

---

## Phase 2 — TCP Client/Server (`server.rs` + `client.rs`)

The same key-value logic, now exposed over a TCP connection. The server holds the map; clients connect and send commands over the network.

### Run the server

```bash
cargo run --bin server
```

The server binds to `127.0.0.1:8080` and waits for incoming connections.

### Run the client (in a separate terminal)

```bash
cargo run --bin client
```

The client connects to the server and enters an interactive prompt. Type commands as usual — responses come back from the server.

### How it works

- The **server** accepts one client at a time, reads newline-delimited commands via a buffered TCP stream, processes them against its `HashMap`, and writes responses back
- The **client** forwards stdin lines to the server and prints whatever the server replies

---

## Project Structure

```
src/
├── main.rs      # Phase 1: standalone CLI
├── server.rs    # Phase 2: TCP server
└── client.rs    # Phase 2: TCP client
```

---

## Limitations & Future Ideas

- The server currently handles **one client at a time** — adding `std::thread` or `tokio` would enable concurrent connections
- Data is **in-memory only** — nothing persists after the server stops
- Values are limited to `u32` — a generic value type would be more flexible
- No authentication or access control

---

## Built With

- **Rust** standard library only — no external crates
- `std::collections::HashMap` for storage
- `std::net::{TcpListener, TcpStream}` for networking
- `std::io::{BufReader, BufRead, Write}` for buffered I/O
