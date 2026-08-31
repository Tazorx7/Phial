# Phial

[![CI](https://github.com/Tazorx7/Phial/actions/workflows/ci.yml/badge.svg)](https://github.com/Tazorx7/Phial/actions/workflows/ci.yml)

<p align="center">
  <img src="./logo.jpg" alt="Phial logo" width="240" />
</p>

Phial is a lightweight Rust micro-framework inspired by Bottle.py, the Python web framework originally created by Marcel Hellkamp and the Bottle contributors.

It preserves the compact, friendly style of Bottle while adapting the design to Rust idioms: strong typing, safer handling, and a clear route-based API.

## Why Phial exists

Bottle.py is famous for being small, readable, and easy to build prototypes with. Phial keeps that spirit in Rust, with a single-file library design and an API centered on `Phial::new()` and route handlers.

## Features

- HTTP methods: GET, POST, PUT, DELETE, PATCH, HEAD, OPTIONS, ANY, PROXY
- Static and dynamic route matching
- Parameterized routes such as `/users/<id>`
- Query-string parsing
- JSON request/response support
- Cookie serialization
- Case-insensitive headers
- Path normalization and URL encoding helpers
- Typed error handling

## Quick start

A minimal quickstart (copy-paste):

1) Create a new app using cargo and add Phial as a dependency:

```bash
cargo new myapp --bin
cd myapp
# Add this to Cargo.toml under [dependencies]
# phial = "0.1.1"
```

If this repository is not published to crates.io yet, you can depend on the git repo instead:

```toml
[dependencies]
phial = { git = "https://github.com/Tazorx7/phial", branch = "master" }
```

2) Add a minimal example in src/main.rs (or copy the example below):

```rust
use std::collections::HashMap;
use std::sync::Arc;
use phial::{Phial, HttpMethod, Request, Response};

fn main() {
    let app = Phial::new();

    app.get("/hello/<name>", Arc::new(|args: &HashMap<String, String>| {
        let name = args.get("name").cloned().unwrap_or_else(|| "world".to_string());
        Ok(Response::with_body(format!("Hello, {}!", name)))
    }), None).unwrap();

    let req = Request::new(HttpMethod::GET, "/hello/Alice".to_string());
    let res = app.handle(&req).unwrap();

    println!("{}", String::from_utf8_lossy(&res.body));
}
```

3) Build and run:

```bash
cargo build
cargo run
```

## Project layout

```text
vial/
├── Cargo.toml
├── LICENSE
├── NOTICE
├── README.md
├── logo.jpg
├── docs/
│   └── USAGE.md
├── src/
│   └── lib.rs
└── target/
```

## Build and test

From the project root:

```bash
cargo build
cargo test
```

To generate API docs:

```bash
cargo doc --open
```

## API usage notes

This is a Bottle-inspired library, not a literal Python Bottle port. It follows the same philosophy but uses Rust conventions and types.

### Typical request flow

1. Register a route with `Phial::get`, `Phial::post`, or `Phial::route`
2. Build a `Request`
3. Call `app.handle(&req)`
4. Inspect the returned `Response`

### Route matching

- `/hello` is a static route
- `/users/<id>` captures `id` and passes it via `HashMap<String, String>`
- Route filters such as `<id:int>` and `<path:path>` are supported

## Original Bottle attribution

This project is inspired by the Bottle framework, originally created by Marcel Hellkamp and maintained by the Bottle contributors.

- Project: https://github.com/bottlepy/bottle
- Author: Marcel Hellkamp
- Upstream authorship is retained in the original Bottle project and in this repository's licensing notices.

Bottle is distributed under the MIT License. This port preserves the attribution and compliance notice in the repository.

## Licensing and compliance

This project is distributed under the MIT License, and the license text is included in [LICENSE](LICENSE).

The original Bottle.py project remains under the MIT License and is credited as follows:

> Copyright (c) 2009-2025, Marcel Hellkamp.
> All rights reserved.

This Phial project is an independent Rust implementation inspired by Bottle, and it is not an official Bottle.py release or maintainer project. The Phial project copyright is shown in [LICENSE](LICENSE).

## Changelog

### 2026-08-29

- Initial public release of the Phial Rust framework
- Phial namespace added as the primary developer-friendly API
- Bottle compatibility alias retained for legacy usage
- Project README, attribution, and license documentation finalized

## Notice on authorship and attribution

This project is not affiliated with, endorsed by, or maintained by the Bottle.py maintainers. It is a clean-room Rust adaptation inspired by the design and spirit of Bottle.

Original Bottle authorship and copyright remain with the Bottle project maintainers and contributors. This port keeps the attribution for transparency and legal compliance.

## Contributing

Contributions are welcome. Please keep the code small, readable, and faithful to the Bottle-inspired design principles.

- Run tests locally: `cargo test`
- Keep code formatted: `cargo fmt`
- Follow Rust idioms and add tests for new behavior

## License

See [LICENSE](LICENSE) for the full MIT license text.
