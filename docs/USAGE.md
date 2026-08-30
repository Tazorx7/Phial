# Phial usage guide

This guide shows the current, preferred API for the Phial Rust framework. The primary namespace is `Phial`, and `Bottle` remains available as a compatibility alias for older Bottle-inspired code.

## Importing the crate

```rust
use std::collections::HashMap;
use std::sync::Arc;

use phial::{HttpMethod, Request, Response, Phial};
```

## Creating an app

```rust
let app = Phial::new();
```

## Registering a simple route

```rust
app.get("/", Arc::new(|_: &HashMap<String, String>| {
    Ok(Response::with_body("Hello from Phial!".to_string()))
}), None).unwrap();
```

## Registering a POST route

```rust
app.post("/create", Arc::new(|_: &HashMap<String, String>| {
    Ok(Response::with_body("Created".to_string()))
}), None).unwrap();
```

## Dynamic route parameters

```rust
app.get("/users/<id>", Arc::new(|args: &HashMap<String, String>| {
    let id = args.get("id").cloned().unwrap_or_else(|| "unknown".to_string());
    Ok(Response::with_body(format!("User ID: {}", id)))
}), None).unwrap();
```

The captured values are passed as a `HashMap<String, String>`, matching the route parameter names.

## Handling a request

```rust
let req = Request::new(HttpMethod::GET, "/users/42".to_string());
let response = app.handle(&req).unwrap();

let body = String::from_utf8_lossy(&response.body);
println!("{}", body);
```

## Query parameters

`Request::new` initializes an empty query string, so you can set it directly when needed:

```rust
let mut req = Request::new(HttpMethod::GET, "/search".to_string());
req.query_string = "q=rust&lang=en".to_string();

let params = req.query_params();
assert_eq!(params.get("q"), Some(&"rust".to_string()));
```

## JSON responses

```rust
let json = serde_json::json!({ "name": "Alice" });
let response = Response::json(&json).unwrap();
assert_eq!(response.headers.get("Content-Type"), Some("application/json".to_string()));
```

## Cookies and headers

```rust
let mut response = Response::new();
response.set_header("X-App".to_string(), "phial".to_string());
response.set_cookie(phial::CookieData::new("session".to_string(), "abc123".to_string()));
response.finalize();
```

## Backward compatibility

Older Bottle-style code can continue to use the alias:

```rust
use phial::{Bottle, Response};

let app = Bottle::new();
```

This alias behaves identically to `Phial`, but `Phial` is the recommended and clearer public API for new projects.

## Licensing and attribution

Phial is inspired by Bottle.py, originally created by Marcel Hellkamp and distributed under the MIT License. This project keeps the original attribution and MIT license text for transparency and compliance.
