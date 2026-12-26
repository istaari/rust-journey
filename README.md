# rust-journey

## What you are building

You are building a **mini Nginx-style HTTP/1.1 web server and reverse proxy from scratch in Rust**.

When finished, the server accepts incoming HTTP/1.1 requests over TCP and:
1. Parses raw TCP bytes into HTTP requests and serializes HTTP responses.
2. Matches routes and converts handler return values into responses using custom macros.
3. Enforces per-client rate limits and tracks request/error counts.
4. Serves static files via `mmap` or returns TTL-cached responses from disk.
5. Appends every request to a crash-safe binary write-ahead log (WAL) with CRC32 checksums.
6. Forwards cache misses to healthy upstream backend servers using round-robin load balancing.

You build this in two stages: first a synchronous HTTP server on OS threads (`proxy-sync`), then the full asynchronous reverse proxy on Tokio (`proxy-server`).

### Example

```sh
# 1. Start the proxy on 127.0.0.1:8080 (forwarding misses to upstream 127.0.0.1:9001)
cargo run -p proxy-server

# 2. First request: forwarded to upstream, cached on disk, and logged to data/access.wal
curl -i http://127.0.0.1:8080/api/items
# HTTP/1.1 200 OK ...

# 3. Second request: served straight from disk cache without hitting upstream
curl -i http://127.0.0.1:8080/api/items
# HTTP/1.1 200 OK ...

# 4. Static file: served zero-copy via mmap
curl -i http://127.0.0.1:8080/static/index.html
# HTTP/1.1 200 OK ...

# 5. Burst past the token-bucket limit: rejected by the rate limiter
curl -i http://127.0.0.1:8080/api/items
# HTTP/1.1 429 Too Many Requests
```

```text
Client (curl)
   │  HTTP/1.1 over TCP
   ▼
06-server (proxy-server) ── async Tokio server, middleware pipeline, load balancer
   ├──▶ 01-proto  (proxy-proto)   Parse Request<'a> & encode Response
   ├──▶ 02-macros (proxy-macros)  #[route], #[derive(IntoResponse)], path_pattern!
   ├──▶ 03-sync   (proxy-sync)    TokenBucket rate limiter, AtomicMetrics, SyncServer
   ├──▶ 04-store  (proxy-store)   AccessLogWal (CRC32) & disk ResponseCache (TTL)
   ├──▶ 05-mem    (proxy-mem)     MmapFile static files, RingBuffer, ByteArena
   ▼
Upstream Backends (round-robin + health checks)
```

## Milestones

| Milestone | Crate | What you build | Rust concepts |
|---|---|---|---|
| `crates/01-proto` | `proxy-proto` | HTTP/1.1 request/response parser & serializer | Lifetimes, `Cow<'a, str>`, `thiserror`, `macro_rules!` |
| `crates/02-macros` | `proxy-macros` | `#[route]`, `#[derive(IntoResponse)]`, `path_pattern!` | Proc macros (`syn`, `quote`, `proc-macro2`) |
| `crates/03-sync` | `proxy-sync` | Thread pool, atomic metrics, sharded map, rate limiter, sync server | `std::thread`, `mpsc`, `Arc`, `RwLock`, atomics, `TcpListener` |
| `crates/04-store` | `proxy-store` | Binary-framed access log WAL, CRC32, disk TTL response cache | `BufReader`/`BufWriter`, binary framing, `serde` |
| `crates/05-mem` | `proxy-mem` | Ring buffer, byte arena, C-layout cache header, `mmap` file reader | `MaybeUninit`, `#[repr(C)]`, raw pointers, `libc::mmap` (`unsafe`) |
| `crates/06-server` | `proxy-server` | Async reverse proxy with middleware, load balancer & shutdown | `tokio`, async traits, `Semaphore`, `watch` channels, `tracing` |

## Development

Each crate starts with `todo!()` stubs and `#[ignore]` smoke tests so the workspace compiles and stays green out of the box. Remove `#[ignore]` (or pass `-- --ignored`) as you implement each milestone.

```sh
cargo test                                     # green baseline (skips #[ignore] stubs)
cargo test -p proxy-proto -- --ignored         # run exercises for one crate
cargo run -p proxy-sync --example sync_server  # run Milestone 3 sync HTTP server
cargo run -p proxy-server                      # run Milestone 6 async reverse proxy
cargo fmt --check                              # check formatting
cargo clippy --workspace --all-targets -- -D warnings  # lint; warnings fail the build
cargo +nightly miri test -p proxy-mem -- --ignored     # optional Miri check for unsafe code
```

See [notes.md](notes.md) for personal Rust mental-model and macro notes.
