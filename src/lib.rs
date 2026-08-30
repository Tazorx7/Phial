//! Phial - A lightweight web micro-framework for Rust inspired by Bottle.py
//!
//! This is a single-file implementation of a WSGI-like web framework
//! following the pseudocode architecture documented in PSEUDOCODE.md

use regex::Regex;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use std::sync::{Arc, Mutex, RwLock};

// ============================================================================
// 1. CORE HTTP TYPES & ENUMS
// ============================================================================

/// HTTP request methods
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
    HEAD,
    OPTIONS,
    ANY,
    PROXY,
}

impl HttpMethod {
    /// Parse HTTP method from string.
    pub fn parse(s: &str) -> Result<Self, String> {
        s.parse()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::GET => "GET",
            HttpMethod::POST => "POST",
            HttpMethod::PUT => "PUT",
            HttpMethod::DELETE => "DELETE",
            HttpMethod::PATCH => "PATCH",
            HttpMethod::HEAD => "HEAD",
            HttpMethod::OPTIONS => "OPTIONS",
            HttpMethod::ANY => "ANY",
            HttpMethod::PROXY => "PROXY",
        }
    }
}

impl FromStr for HttpMethod {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_uppercase().as_str() {
            "GET" => Ok(HttpMethod::GET),
            "POST" => Ok(HttpMethod::POST),
            "PUT" => Ok(HttpMethod::PUT),
            "DELETE" => Ok(HttpMethod::DELETE),
            "PATCH" => Ok(HttpMethod::PATCH),
            "HEAD" => Ok(HttpMethod::HEAD),
            "OPTIONS" => Ok(HttpMethod::OPTIONS),
            "ANY" => Ok(HttpMethod::ANY),
            "PROXY" => Ok(HttpMethod::PROXY),
            _ => Err(format!("Unknown HTTP method: {}", s)),
        }
    }
}

/// Standard HTTP status codes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpStatus {
    Continue = 100,
    OK = 200,
    Created = 201,
    Accepted = 202,
    NoContent = 204,
    BadRequest = 400,
    Unauthorized = 401,
    Forbidden = 403,
    NotFound = 404,
    MethodNotAllowed = 405,
    Conflict = 409,
    InternalServerError = 500,
    NotImplemented = 501,
    ServiceUnavailable = 503,
}

impl HttpStatus {
    pub fn code(&self) -> u16 {
        *self as u16
    }

    pub fn reason(&self) -> &'static str {
        match self {
            HttpStatus::Continue => "Continue",
            HttpStatus::OK => "OK",
            HttpStatus::Created => "Created",
            HttpStatus::Accepted => "Accepted",
            HttpStatus::NoContent => "No Content",
            HttpStatus::BadRequest => "Bad Request",
            HttpStatus::Unauthorized => "Unauthorized",
            HttpStatus::Forbidden => "Forbidden",
            HttpStatus::NotFound => "Not Found",
            HttpStatus::MethodNotAllowed => "Method Not Allowed",
            HttpStatus::Conflict => "Conflict",
            HttpStatus::InternalServerError => "Internal Server Error",
            HttpStatus::NotImplemented => "Not Implemented",
            HttpStatus::ServiceUnavailable => "Service Unavailable",
        }
    }
}

// ============================================================================
// 2. HEADER DICTIONARY & COOKIES
// ============================================================================

/// Case-insensitive header storage supporting multiple values per key
#[derive(Debug, Clone)]
pub struct HeaderDict {
    headers: HashMap<String, Vec<String>>,
}

impl HeaderDict {
    pub fn new() -> Self {
        HeaderDict {
            headers: HashMap::new(),
        }
    }

    /// Normalize header name (case-insensitive)
    fn normalize_key(key: &str) -> String {
        key.to_lowercase().replace('_', "-")
    }

    /// Get most recent value for header (case-insensitive)
    pub fn get(&self, key: &str) -> Option<String> {
        let normalized = Self::normalize_key(key);
        self.headers
            .get(&normalized)
            .and_then(|v| v.last())
            .cloned()
    }

    /// Get all values for a header
    pub fn get_all(&self, key: &str) -> Vec<String> {
        let normalized = Self::normalize_key(key);
        self.headers.get(&normalized).cloned().unwrap_or_default()
    }

    /// Set header (replaces existing)
    pub fn set(&mut self, key: String, value: String) {
        let normalized = Self::normalize_key(&key);
        self.headers.insert(normalized, vec![value]);
    }

    /// Add header (appends to existing)
    pub fn add(&mut self, key: String, value: String) {
        let normalized = Self::normalize_key(&key);
        self.headers.entry(normalized).or_default().push(value);
    }

    /// Get header or default
    pub fn get_or(&self, key: &str, default: &str) -> String {
        self.get(key).unwrap_or_else(|| default.to_string())
    }

    /// Check if header exists
    pub fn contains(&self, key: &str) -> bool {
        let normalized = Self::normalize_key(key);
        self.headers.contains_key(&normalized)
    }

    /// Iterate over all headers
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Vec<String>)> {
        self.headers.iter()
    }

    /// Convert to vector of (key, value) pairs
    pub fn to_vec(&self) -> Vec<(String, String)> {
        let mut result = Vec::new();
        for (key, values) in &self.headers {
            for value in values {
                result.push((key.clone(), value.clone()));
            }
        }
        result
    }
}

impl Default for HeaderDict {
    fn default() -> Self {
        Self::new()
    }
}

/// Cookie configuration
#[derive(Debug, Clone)]
pub struct CookieData {
    pub name: String,
    pub value: String,
    pub expires: Option<String>,
    pub max_age: Option<u32>,
    pub domain: Option<String>,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: Option<String>,
}

impl CookieData {
    pub fn new(name: String, value: String) -> Self {
        CookieData {
            name,
            value,
            expires: None,
            max_age: None,
            domain: None,
            path: "/".to_string(),
            secure: false,
            http_only: false,
            same_site: None,
        }
    }

    /// Serialize cookie to Set-Cookie header format
    pub fn to_header_value(&self) -> String {
        let mut cookie = format!("{}={}", self.name, self.value);

        if let Some(ref expires) = self.expires {
            cookie.push_str(&format!("; Expires={}", expires));
        }

        if let Some(max_age) = self.max_age {
            cookie.push_str(&format!("; Max-Age={}", max_age));
        }

        if let Some(ref domain) = self.domain {
            cookie.push_str(&format!("; Domain={}", domain));
        }

        cookie.push_str(&format!("; Path={}", self.path));

        if self.secure {
            cookie.push_str("; Secure");
        }

        if self.http_only {
            cookie.push_str("; HttpOnly");
        }

        if let Some(ref same_site) = self.same_site {
            cookie.push_str(&format!("; SameSite={}", same_site));
        }

        cookie
    }
}

// ============================================================================
// 3. ROUTE PATTERNS & MATCHING
// ============================================================================

#[allow(clippy::type_complexity)]
type RouteValueConverter = Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>;
#[allow(clippy::type_complexity)]
type RouteToken = (String, Option<String>, Option<String>);

/// A filter for route parameter type conversion.
pub type FilterFn = fn(&str) -> Result<String, String>;

/// Route filter for type conversion and validation
#[derive(Clone)]
pub struct RouteFilter {
    pub pattern: String,
    pub to_value: Option<RouteValueConverter>,
}

impl fmt::Debug for RouteFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RouteFilter")
            .field("pattern", &self.pattern)
            .field("to_value", &"<function>")
            .finish()
    }
}

/// Compiled route pattern for efficient matching
#[derive(Clone)]
pub struct CompiledRoute {
    pub original_rule: String,
    pub regex: Arc<Regex>,
    pub param_names: Vec<String>,
    pub filters: Arc<HashMap<String, RouteFilter>>,
}

impl fmt::Debug for CompiledRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CompiledRoute")
            .field("original_rule", &self.original_rule)
            .field("regex", &"<regex>")
            .field("param_names", &self.param_names)
            .finish()
    }
}

/// Result of route matching
#[derive(Debug, Clone)]
pub struct RouteMatch {
    pub url_args: HashMap<String, String>,
}

// ============================================================================
// 4. ROUTER IMPLEMENTATION
// ============================================================================

/// Route handler function type - supports both functions and closures
pub type RouteHandler =
    dyn Fn(&HashMap<String, String>) -> Result<Response, BottleError> + Send + Sync;

/// Route definition
#[derive(Clone)]
pub struct Route {
    pub rule: String,
    pub method: HttpMethod,
    pub handler: Arc<RouteHandler>,
    pub name: Option<String>,
}

impl fmt::Debug for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Route")
            .field("rule", &self.rule)
            .field("method", &self.method)
            .field("name", &self.name)
            .finish()
    }
}

/// Main router for matching requests to handlers
#[derive(Clone)]
pub struct Router {
    rules: Arc<RwLock<Vec<Route>>>,
    static_routes: Arc<RwLock<HashMap<String, Arc<RouteHandler>>>>,
    dynamic_routes: Arc<RwLock<HashMap<String, Vec<CompiledRoute>>>>,
    strict_order: bool,
}

impl Router {
    pub fn new(strict_order: bool) -> Self {
        Router {
            rules: Arc::new(RwLock::new(Vec::new())),
            static_routes: Arc::new(RwLock::new(HashMap::new())),
            dynamic_routes: Arc::new(RwLock::new(HashMap::new())),
            strict_order,
        }
    }

    /// Add a route to the router
    pub fn add(
        &self,
        rule: String,
        method: HttpMethod,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        let route = Route {
            rule: rule.clone(),
            method,
            handler: handler.clone(),
            name,
        };

        let is_static = Self::is_static_route(&rule);

        if is_static && !self.strict_order {
            let mut static_routes = self.static_routes.write().unwrap();
            let key = format!("{:?}:{}", method, rule);
            static_routes.insert(key, handler);
        } else {
            let compiled = Self::compile_route(&rule)?;
            let mut dynamic = self.dynamic_routes.write().unwrap();
            let key = format!("{:?}", method);
            dynamic.entry(key).or_default().push(compiled);
        }

        let mut rules = self.rules.write().unwrap();
        rules.push(route);

        Ok(())
    }

    /// Check if route is static (no parameters)
    fn is_static_route(rule: &str) -> bool {
        !rule.contains('<') && !rule.contains(':')
    }

    /// Parse route tokens (path segments and parameters)
    fn parse_route_tokens(rule: &str) -> Result<Vec<RouteToken>, BottleError> {
        let mut tokens = Vec::new();
        let param_pattern =
            Regex::new(r"<([a-zA-Z_][a-zA-Z_0-9]*)?(?::([a-zA-Z_]*)?(?::([^>]+))?)?>")?;

        let mut last_pos = 0;

        for cap in param_pattern.captures_iter(rule) {
            let match_start = cap.get(0).unwrap().start();

            // Add literal part before parameter
            if match_start > last_pos {
                let literal = rule[last_pos..match_start].to_string();
                if !literal.is_empty() {
                    tokens.push((literal, None, None));
                }
            }

            let name = cap
                .get(1)
                .map(|m| m.as_str().to_string())
                .unwrap_or_else(|| "anon".to_string());
            let filter_type = cap
                .get(2)
                .map(|m| m.as_str().to_string())
                .or_else(|| Some("str".to_string()));
            let filter_config = cap.get(3).map(|m| m.as_str().to_string());

            tokens.push((name, filter_type, filter_config));

            last_pos = cap.get(0).unwrap().end();
        }

        // Add remaining literal part
        if last_pos < rule.len() {
            let literal = rule[last_pos..].to_string();
            if !literal.is_empty() {
                tokens.push((literal, None, None));
            }
        }

        if tokens.is_empty() {
            tokens.push((rule.to_string(), None, None));
        }

        Ok(tokens)
    }

    /// Compile a route rule into a regex pattern
    fn compile_route(rule: &str) -> Result<CompiledRoute, BottleError> {
        let tokens = Self::parse_route_tokens(rule)?;
        let mut pattern = String::from("^");
        let mut param_names = Vec::new();
        let mut filters = HashMap::new();

        for (text, filter_type, _filter_config) in tokens {
            if let Some(ftype) = filter_type {
                // This is a parameter
                let param_pattern = match ftype.as_str() {
                    "int" => r"(\d+)",
                    "float" => r"([\d.]+)",
                    "path" => r"(.+?)",
                    _ => r"([^/]+)",
                };

                let param_name = if text.starts_with("anon") {
                    format!("_{}", param_names.len())
                } else {
                    text
                };

                pattern.push_str(&format!("({})", param_pattern));
                param_names.push(param_name.clone());

                // Create filter
                let filter = RouteFilter {
                    pattern: param_pattern.to_string(),
                    to_value: None,
                };
                filters.insert(param_name, filter);
            } else {
                // This is a literal part
                pattern.push_str(&regex::escape(&text));
            }
        }

        pattern.push('$');

        let regex = Regex::new(&pattern)?;

        Ok(CompiledRoute {
            original_rule: rule.to_string(),
            regex: Arc::new(regex),
            param_names,
            filters: Arc::new(filters),
        })
    }

    /// Match a path against registered routes
    pub fn match_path(
        &self,
        path: &str,
        method: HttpMethod,
    ) -> Result<(Arc<RouteHandler>, HashMap<String, String>), BottleError> {
        // Try static routes first (if not strict order)
        if !self.strict_order {
            let static_routes = self.static_routes.read().unwrap();
            let key = format!("{:?}:{}", method, path);
            if let Some(handler) = static_routes.get(&key) {
                return Ok((handler.clone(), HashMap::new()));
            }
        }

        // Try dynamic routes
        let dynamic = self.dynamic_routes.read().unwrap();
        let method_key = format!("{:?}", method);

        if let Some(routes) = dynamic.get(&method_key) {
            for route in routes {
                if let Some(caps) = route.regex.captures(path) {
                    let mut url_args = HashMap::new();

                    for (i, param_name) in route.param_names.iter().enumerate() {
                        if let Some(mat) = caps.get(i + 1) {
                            url_args.insert(param_name.clone(), mat.as_str().to_string());
                        }
                    }

                    // Get the handler from routes
                    let rules = self.rules.read().unwrap();
                    if let Some(route_def) = rules
                        .iter()
                        .find(|r| r.rule == route.original_rule && r.method == method)
                    {
                        return Ok((route_def.handler.clone(), url_args));
                    }
                }
            }
        }

        Err(BottleError::NotFound(path.to_string()))
    }
}

// ============================================================================
// 5. REQUEST STRUCTURE
// ============================================================================

/// HTTP Request
#[derive(Debug, Clone)]
pub struct Request {
    pub method: HttpMethod,
    pub path: String,
    pub query_string: String,
    pub headers: HeaderDict,
    pub body: Vec<u8>,
    pub environ: HashMap<String, String>,
}

impl Request {
    pub fn new(method: HttpMethod, path: String) -> Self {
        Request {
            method,
            path: normalize_path(&path),
            query_string: String::new(),
            headers: HeaderDict::new(),
            body: Vec::new(),
            environ: HashMap::new(),
        }
    }

    /// Get query parameters
    pub fn query_params(&self) -> HashMap<String, String> {
        parse_query_string(&self.query_string)
    }

    /// Get a single query parameter
    pub fn get_query(&self, key: &str) -> Option<String> {
        self.query_params().get(key).cloned()
    }

    /// Get request header
    pub fn get_header(&self, key: &str) -> Option<String> {
        self.headers.get(key)
    }

    /// Get request content type
    pub fn content_type(&self) -> String {
        self.headers
            .get("content-type")
            .unwrap_or_else(|| "text/plain".to_string())
            .to_lowercase()
    }

    /// Get request content length
    pub fn content_length(&self) -> usize {
        self.headers
            .get("content-length")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }

    /// Parse body as JSON
    pub fn json(&self) -> Result<serde_json::Value, BottleError> {
        serde_json::from_slice(&self.body).map_err(|e| BottleError::JsonError(e.to_string()))
    }

    /// Get body as string
    pub fn body_str(&self) -> Result<String, std::string::FromUtf8Error> {
        String::from_utf8(self.body.clone())
    }
}

// ============================================================================
// 6. RESPONSE STRUCTURE
// ============================================================================

/// HTTP Response
#[derive(Debug, Clone)]
pub struct Response {
    pub status: HttpStatus,
    pub headers: HeaderDict,
    pub body: Vec<u8>,
    pub cookies: Vec<CookieData>,
}

impl Response {
    pub fn new() -> Self {
        let mut headers = HeaderDict::new();
        headers.set(
            "Content-Type".to_string(),
            "text/plain; charset=UTF-8".to_string(),
        );

        Response {
            status: HttpStatus::OK,
            headers,
            body: Vec::new(),
            cookies: Vec::new(),
        }
    }

    /// Create response with body
    pub fn with_body(body: String) -> Self {
        let mut resp = Response::new();
        resp.body = body.into_bytes();
        resp
    }

    /// Create JSON response
    pub fn json(value: &serde_json::Value) -> Result<Self, BottleError> {
        let mut resp = Response::new();
        resp.headers
            .set("Content-Type".to_string(), "application/json".to_string());
        resp.body = serde_json::to_vec(value).map_err(|e| BottleError::JsonError(e.to_string()))?;
        Ok(resp)
    }

    /// Set status code
    pub fn set_status(&mut self, status: HttpStatus) {
        self.status = status;
    }

    /// Set response header
    pub fn set_header(&mut self, key: String, value: String) {
        self.headers.set(key, value);
    }

    /// Add response header
    pub fn add_header(&mut self, key: String, value: String) {
        self.headers.add(key, value);
    }

    /// Set response body
    pub fn set_body(&mut self, body: String) {
        self.body = body.into_bytes();
    }

    /// Set cookie
    pub fn set_cookie(&mut self, cookie: CookieData) {
        self.cookies.push(cookie);
    }

    /// Get status line (e.g., "200 OK")
    pub fn status_line(&self) -> String {
        format!("{} {}", self.status.code(), self.status.reason())
    }

    /// Get HTTP version and status line
    pub fn http_status_line(&self) -> String {
        format!("HTTP/1.1 {}", self.status_line())
    }

    /// Add all cookies to headers
    pub fn finalize(&mut self) {
        let cookie_headers: Vec<String> =
            self.cookies.iter().map(|c| c.to_header_value()).collect();
        for header in cookie_headers {
            self.add_header("Set-Cookie".to_string(), header);
        }
    }
}

impl Default for Response {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// 7. ERROR HANDLING
// ============================================================================

/// Bottle error types
#[derive(Debug, Clone)]
pub enum BottleError {
    NotFound(String),
    MethodNotAllowed(String),
    BadRequest(String),
    InternalServerError(String),
    JsonError(String),
    RegexError(String),
    InvalidRoute(String),
}

impl fmt::Display for BottleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BottleError::NotFound(msg) => write!(f, "Not Found: {}", msg),
            BottleError::MethodNotAllowed(msg) => write!(f, "Method Not Allowed: {}", msg),
            BottleError::BadRequest(msg) => write!(f, "Bad Request: {}", msg),
            BottleError::InternalServerError(msg) => write!(f, "Internal Server Error: {}", msg),
            BottleError::JsonError(msg) => write!(f, "JSON Error: {}", msg),
            BottleError::RegexError(msg) => write!(f, "Regex Error: {}", msg),
            BottleError::InvalidRoute(msg) => write!(f, "Invalid Route: {}", msg),
        }
    }
}

impl From<regex::Error> for BottleError {
    fn from(err: regex::Error) -> Self {
        BottleError::RegexError(err.to_string())
    }
}

impl std::error::Error for BottleError {}

// ============================================================================
// 8. APPLICATION (BOTTLE)
// ============================================================================

/// Main Phial application.
///
/// Bottle is kept as a compatibility alias for existing code, but Phial is the
/// primary namespace and the preferred public API.
#[derive(Clone)]
pub struct Phial {
    pub router: Router,
    pub config: Arc<Mutex<HashMap<String, String>>>,
    pub error_handlers: Arc<Mutex<HashMap<u16, Arc<RouteHandler>>>>,
}

/// Backward-compatible alias for older Bottle-inspired code.
pub type Bottle = Phial;

impl Phial {
    /// Create new Phial application
    pub fn new() -> Self {
        Phial {
            router: Router::new(false),
            config: Arc::new(Mutex::new(HashMap::new())),
            error_handlers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Register a GET route
    pub fn get(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::GET, handler, name)
    }

    /// Register a POST route
    pub fn post(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::POST, handler, name)
    }

    /// Register a PUT route
    pub fn put(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::PUT, handler, name)
    }

    /// Register a DELETE route
    pub fn delete(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::DELETE, handler, name)
    }

    /// Register a PATCH route
    pub fn patch(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::PATCH, handler, name)
    }

    /// Register a route for any HTTP method
    pub fn route(
        &self,
        path: &str,
        handler: Arc<RouteHandler>,
        name: Option<String>,
    ) -> Result<(), BottleError> {
        self.router
            .add(path.to_string(), HttpMethod::ANY, handler, name)
    }

    /// Register error handler
    pub fn error_handler(&self, status: HttpStatus, handler: Arc<RouteHandler>) {
        let mut handlers = self.error_handlers.lock().unwrap();
        handlers.insert(status.code(), handler);
    }

    /// Handle a request
    pub fn handle(&self, req: &Request) -> Result<Response, BottleError> {
        match self.router.match_path(&req.path, req.method) {
            Ok((handler, args)) => handler(&args),
            Err(e) => match e {
                BottleError::NotFound(_) => {
                    let mut resp = Response::new();
                    resp.set_status(HttpStatus::NotFound);
                    resp.set_body("404 Not Found".to_string());
                    Ok(resp)
                }
                _ => {
                    let mut resp = Response::new();
                    resp.set_status(HttpStatus::InternalServerError);
                    resp.set_body(format!("500 Internal Server Error: {}", e));
                    Ok(resp)
                }
            },
        }
    }

    /// Set configuration value
    pub fn set_config(&self, key: &str, value: &str) {
        let mut config = self.config.lock().unwrap();
        config.insert(key.to_string(), value.to_string());
    }

    /// Get configuration value
    pub fn get_config(&self, key: &str) -> Option<String> {
        let config = self.config.lock().unwrap();
        config.get(key).cloned()
    }
}

impl Default for Phial {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// 9. UTILITY FUNCTIONS
// ============================================================================

/// Normalize path (ensure leading slash)
pub fn normalize_path(path: &str) -> String {
    if path.is_empty() || path == "/" {
        "/".to_string()
    } else {
        let normalized = if !path.starts_with('/') {
            format!("/{}", path)
        } else {
            path.to_string()
        };
        normalized.trim_end_matches('/').to_string()
    }
}

/// Parse query string into key-value pairs
pub fn parse_query_string(query: &str) -> HashMap<String, String> {
    let mut params = HashMap::new();

    if query.is_empty() {
        return params;
    }

    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            let decoded_key = url_decode(key).unwrap_or_else(|_| key.to_string());
            let decoded_value = url_decode(value).unwrap_or_else(|_| value.to_string());
            params.insert(decoded_key, decoded_value);
        } else {
            let decoded_key = url_decode(pair).unwrap_or_else(|_| pair.to_string());
            params.insert(decoded_key, String::new());
        }
    }

    params
}

/// URL decode a string
pub fn url_decode(s: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '%' => {
                let hex: String = chars.by_ref().take(2).collect();
                if let Ok(byte) = u8::from_str_radix(&hex, 16) {
                    result.push(byte as char);
                } else {
                    return Err("Invalid hex sequence".to_string());
                }
            }
            '+' => result.push(' '),
            _ => result.push(ch),
        }
    }

    Ok(result)
}

/// URL encode a string
pub fn url_encode(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "+".to_string(),
            _ => format!("%{:02X}", c as u8),
        })
        .collect()
}

/// HTML escape a string
pub fn html_escape(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '&' => "&amp;".to_string(),
            '"' => "&quot;".to_string(),
            '\'' => "&#39;".to_string(),
            _ => c.to_string(),
        })
        .collect()
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // ========== HTTP METHOD TESTS ==========
    #[test]
    fn test_http_method_from_str() {
        assert_eq!(HttpMethod::from_str("GET").unwrap(), HttpMethod::GET);
        assert_eq!(HttpMethod::from_str("get").unwrap(), HttpMethod::GET);
        assert_eq!(HttpMethod::from_str("POST").unwrap(), HttpMethod::POST);
        assert_eq!(HttpMethod::from_str("DELETE").unwrap(), HttpMethod::DELETE);
        assert!(HttpMethod::from_str("INVALID").is_err());
    }

    #[test]
    fn test_http_method_as_str() {
        assert_eq!(HttpMethod::GET.as_str(), "GET");
        assert_eq!(HttpMethod::POST.as_str(), "POST");
        assert_eq!(HttpMethod::PUT.as_str(), "PUT");
    }

    #[test]
    fn test_http_status_codes() {
        assert_eq!(HttpStatus::OK.code(), 200);
        assert_eq!(HttpStatus::NotFound.code(), 404);
        assert_eq!(HttpStatus::InternalServerError.code(), 500);
    }

    #[test]
    fn test_http_status_reason() {
        assert_eq!(HttpStatus::OK.reason(), "OK");
        assert_eq!(HttpStatus::NotFound.reason(), "Not Found");
        assert_eq!(
            HttpStatus::InternalServerError.reason(),
            "Internal Server Error"
        );
    }

    // ========== HEADER DICTIONARY TESTS ==========
    #[test]
    fn test_header_dict_case_insensitive() {
        let mut headers = HeaderDict::new();
        headers.set("Content-Type".to_string(), "text/html".to_string());

        assert_eq!(headers.get("content-type"), Some("text/html".to_string()));
        assert_eq!(headers.get("CONTENT-TYPE"), Some("text/html".to_string()));
        assert_eq!(headers.get("Content-Type"), Some("text/html".to_string()));
    }

    #[test]
    fn test_header_dict_multiple_values() {
        let mut headers = HeaderDict::new();
        headers.add("Set-Cookie".to_string(), "session=abc".to_string());
        headers.add("Set-Cookie".to_string(), "token=xyz".to_string());

        let all = headers.get_all("Set-Cookie");
        assert_eq!(all.len(), 2);
        assert_eq!(all[0], "session=abc");
        assert_eq!(all[1], "token=xyz");
    }

    #[test]
    fn test_header_dict_contains() {
        let mut headers = HeaderDict::new();
        headers.set("Authorization".to_string(), "Bearer token".to_string());

        assert!(headers.contains("authorization"));
        assert!(headers.contains("Authorization"));
        assert!(!headers.contains("X-Custom"));
    }

    // ========== COOKIE TESTS ==========
    #[test]
    fn test_cookie_to_header_value() {
        let cookie = CookieData {
            name: "session".to_string(),
            value: "abc123".to_string(),
            expires: None,
            max_age: Some(3600),
            domain: Some("example.com".to_string()),
            path: "/".to_string(),
            secure: true,
            http_only: true,
            same_site: Some("Strict".to_string()),
        };

        let header = cookie.to_header_value();
        assert!(header.contains("session=abc123"));
        assert!(header.contains("Max-Age=3600"));
        assert!(header.contains("Domain=example.com"));
        assert!(header.contains("Secure"));
        assert!(header.contains("HttpOnly"));
        assert!(header.contains("SameSite=Strict"));
    }

    // ========== PATH NORMALIZATION TESTS ==========
    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path(""), "/");
        assert_eq!(normalize_path("/"), "/");
        assert_eq!(normalize_path("api"), "/api");
        assert_eq!(normalize_path("/api"), "/api");
        assert_eq!(normalize_path("/api/users"), "/api/users");
        assert_eq!(normalize_path("api/users/"), "/api/users");
    }

    // ========== URL ENCODING/DECODING TESTS ==========
    #[test]
    fn test_url_encode() {
        assert_eq!(url_encode("hello world"), "hello+world");
        assert_eq!(url_encode("test@example.com"), "test%40example.com");
        assert_eq!(url_encode("path/to/file"), "path%2Fto%2Ffile");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(url_decode("hello+world").unwrap(), "hello world");
        assert_eq!(
            url_decode("test%40example.com").unwrap(),
            "test@example.com"
        );
        assert_eq!(url_decode("hello%20world").unwrap(), "hello world");
    }

    #[test]
    fn test_url_roundtrip() {
        let original = "user@example.com with spaces";
        let encoded = url_encode(original);
        let decoded = url_decode(&encoded).unwrap();
        assert_eq!(decoded, original);
    }

    // ========== QUERY STRING PARSING TESTS ==========
    #[test]
    fn test_parse_query_string() {
        let query = "name=John&age=30&city=New+York";
        let params = parse_query_string(query);

        assert_eq!(params.get("name"), Some(&"John".to_string()));
        assert_eq!(params.get("age"), Some(&"30".to_string()));
        assert_eq!(params.get("city"), Some(&"New York".to_string()));
    }

    #[test]
    fn test_parse_query_string_empty() {
        let params = parse_query_string("");
        assert!(params.is_empty());
    }

    #[test]
    fn test_parse_query_string_single_param() {
        let params = parse_query_string("key=value");
        assert_eq!(params.get("key"), Some(&"value".to_string()));
    }

    // ========== HTML ESCAPE TESTS ==========
    #[test]
    fn test_html_escape() {
        assert_eq!(html_escape("<script>"), "&lt;script&gt;");
        assert_eq!(html_escape("Hello & goodbye"), "Hello &amp; goodbye");
        assert_eq!(html_escape(r#""quoted""#), "&quot;quoted&quot;");
        assert_eq!(html_escape("It's here"), "It&#39;s here");
    }

    // ========== REQUEST TESTS ==========
    #[test]
    fn test_request_creation() {
        let req = Request::new(HttpMethod::GET, "/api/users".to_string());
        assert_eq!(req.method, HttpMethod::GET);
        assert_eq!(req.path, "/api/users");
        assert_eq!(req.content_type(), "text/plain");
    }

    #[test]
    fn test_request_query_params() {
        let mut req = Request::new(HttpMethod::GET, "/search".to_string());
        req.query_string = "q=rust&limit=10".to_string();

        let params = req.query_params();
        assert_eq!(params.get("q"), Some(&"rust".to_string()));
        assert_eq!(params.get("limit"), Some(&"10".to_string()));
    }

    #[test]
    fn test_request_json() {
        let mut req = Request::new(HttpMethod::POST, "/api/data".to_string());
        req.body = br#"{"name":"John","age":30}"#.to_vec();

        let json = req.json().unwrap();
        assert_eq!(json["name"], "John");
        assert_eq!(json["age"], 30);
    }

    // ========== RESPONSE TESTS ==========
    #[test]
    fn test_response_creation() {
        let resp = Response::new();
        assert_eq!(resp.status.code(), 200);
        assert!(resp.headers.contains("Content-Type"));
    }

    #[test]
    fn test_response_with_body() {
        let resp = Response::with_body("Hello, World!".to_string());
        assert_eq!(resp.body, b"Hello, World!");
    }

    #[test]
    fn test_response_json() {
        let json = serde_json::json!({ "status": "ok", "code": 200 });
        let resp = Response::json(&json).unwrap();

        assert_eq!(
            resp.headers.get("Content-Type"),
            Some("application/json".to_string())
        );
        assert_eq!(resp.body, serde_json::to_vec(&json).unwrap());
    }

    #[test]
    fn test_response_set_header() {
        let mut resp = Response::new();
        resp.set_header("X-Custom-Header".to_string(), "custom-value".to_string());

        assert_eq!(
            resp.headers.get("X-Custom-Header"),
            Some("custom-value".to_string())
        );
    }

    #[test]
    fn test_response_set_cookie() {
        let mut resp = Response::new();
        let cookie = CookieData::new("session".to_string(), "abc123".to_string());
        resp.set_cookie(cookie);

        assert_eq!(resp.cookies.len(), 1);
        assert_eq!(resp.cookies[0].name, "session");
    }

    #[test]
    fn test_response_status_line() {
        let mut resp = Response::new();
        assert_eq!(resp.status_line(), "200 OK");

        resp.set_status(HttpStatus::NotFound);
        assert_eq!(resp.status_line(), "404 Not Found");

        resp.set_status(HttpStatus::InternalServerError);
        assert_eq!(resp.status_line(), "500 Internal Server Error");
    }

    // ========== ROUTER TESTS ==========
    #[test]
    fn test_router_static_route() {
        let router = Router::new(false);
        let handler =
            Arc::new(|_: &HashMap<String, String>| Ok(Response::with_body("Hello".to_string())));

        router
            .add("/hello".to_string(), HttpMethod::GET, handler.clone(), None)
            .unwrap();

        let mut req = Request::new(HttpMethod::GET, "/hello".to_string());
        req.path = normalize_path("/hello");

        let (_matched_handler, args) = router.match_path(&req.path, HttpMethod::GET).unwrap();
        assert_eq!(args.len(), 0);
    }

    #[test]
    fn test_router_parse_tokens() {
        let tokens = Router::parse_route_tokens("/users/<id:int>").unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].0, "/users/");
        assert_eq!(tokens[1].0, "id");
        assert_eq!(tokens[1].1, Some("int".to_string()));
    }

    #[test]
    fn test_router_parse_tokens_multiple_params() {
        let tokens = Router::parse_route_tokens("/api/<version>/items/<id:int>").unwrap();
        assert!(tokens.iter().any(|(t, _f, _c)| t.contains("version")));
        assert!(tokens
            .iter()
            .any(|(t, f, _c)| t.contains("id") && f.as_ref().is_some_and(|ft| ft == "int")));
    }

    #[test]
    fn test_router_dynamic_route() {
        let router = Router::new(false);
        let handler = Arc::new(|args: &HashMap<String, String>| {
            let id = args.get("id").map(|s| s.as_str()).unwrap_or("unknown");
            Ok(Response::with_body(format!("User ID: {}", id)))
        });

        router
            .add("/users/<id>".to_string(), HttpMethod::GET, handler, None)
            .unwrap();

        let (_, args) = router.match_path("/users/123", HttpMethod::GET).unwrap();
        assert_eq!(args.get("id"), Some(&"123".to_string()));
    }

    #[test]
    fn test_router_not_found() {
        let router = Router::new(false);
        let handler = Arc::new(|_: &HashMap<String, String>| Ok(Response::new()));

        router
            .add("/hello".to_string(), HttpMethod::GET, handler, None)
            .unwrap();

        let result = router.match_path("/nonexistent", HttpMethod::GET);
        assert!(result.is_err());
    }

    // ========== BOTTLE APPLICATION TESTS ==========
    #[test]
    fn test_bottle_get_route() {
        let app = Bottle::new();
        let handler = Arc::new(|_: &HashMap<String, String>| {
            Ok(Response::with_body("GET response".to_string()))
        });

        app.get("/", handler, None).unwrap();

        let req = Request::new(HttpMethod::GET, "/".to_string());
        let resp = app.handle(&req).unwrap();
        assert_eq!(resp.status.code(), 200);
    }

    #[test]
    fn test_bottle_post_route() {
        let app = Bottle::new();
        let handler = Arc::new(|_: &HashMap<String, String>| {
            Ok(Response::with_body("POST response".to_string()))
        });

        app.post("/create", handler, None).unwrap();

        let req = Request::new(HttpMethod::POST, "/create".to_string());
        let resp = app.handle(&req).unwrap();
        assert_eq!(resp.status.code(), 200);
    }

    #[test]
    fn test_bottle_route_with_params() {
        let app = Bottle::new();
        let handler = Arc::new(|args: &HashMap<String, String>| {
            let default_user = "unknown".to_string();
            let user_id = args.get("id").unwrap_or(&default_user);
            Ok(Response::with_body(format!("User: {}", user_id)))
        });

        app.get("/users/<id>", handler, None).unwrap();

        let req = Request::new(HttpMethod::GET, "/users/42".to_string());
        let resp = app.handle(&req).unwrap();
        assert_eq!(String::from_utf8(resp.body).unwrap(), "User: 42");
    }

    #[test]
    fn test_bottle_404() {
        let app = Bottle::new();
        let handler =
            Arc::new(|_: &HashMap<String, String>| Ok(Response::with_body("Hello".to_string())));

        app.get("/exists", handler, None).unwrap();

        let req = Request::new(HttpMethod::GET, "/doesnotexist".to_string());
        let resp = app.handle(&req).unwrap();
        assert_eq!(resp.status.code(), 404);
    }

    #[test]
    fn test_bottle_config() {
        let app = Bottle::new();
        app.set_config("debug", "true");

        assert_eq!(app.get_config("debug"), Some("true".to_string()));
        assert_eq!(app.get_config("nonexistent"), None);
    }

    #[test]
    fn test_bottle_multiple_routes() {
        let app = Bottle::new();

        let get_handler =
            Arc::new(|_: &HashMap<String, String>| Ok(Response::with_body("GET".to_string())));

        let post_handler =
            Arc::new(|_: &HashMap<String, String>| Ok(Response::with_body("POST".to_string())));

        app.get("/api", get_handler, None).unwrap();
        app.post("/api", post_handler, None).unwrap();

        let get_req = Request::new(HttpMethod::GET, "/api".to_string());
        let post_req = Request::new(HttpMethod::POST, "/api".to_string());

        let get_resp = app.handle(&get_req).unwrap();
        let post_resp = app.handle(&post_req).unwrap();

        assert_eq!(String::from_utf8(get_resp.body).unwrap(), "GET");
        assert_eq!(String::from_utf8(post_resp.body).unwrap(), "POST");
    }

    // ========== ERROR HANDLING TESTS ==========
    #[test]
    fn test_bottle_error_display() {
        let err = BottleError::NotFound("test".to_string());
        assert_eq!(err.to_string(), "Not Found: test");

        let err = BottleError::BadRequest("invalid".to_string());
        assert_eq!(err.to_string(), "Bad Request: invalid");
    }

    // ========== ROUTE COMPILATION TESTS ==========
    #[test]
    fn test_compile_simple_route() {
        let compiled = Router::compile_route("/api/users").unwrap();
        assert_eq!(compiled.param_names.len(), 0);
        assert!(compiled.regex.is_match("/api/users"));
        assert!(!compiled.regex.is_match("/api/users/123"));
    }

    #[test]
    fn test_compile_route_with_int_param() {
        let compiled = Router::compile_route("/users/<id:int>").unwrap();
        assert_eq!(compiled.param_names.len(), 1);
        assert!(compiled.regex.is_match("/users/123"));
        assert!(!compiled.regex.is_match("/users/abc"));
    }

    #[test]
    fn test_compile_route_with_path_param() {
        let compiled = Router::compile_route("/files/<path:path>").unwrap();
        assert!(compiled.regex.is_match("/files/folder/file.txt"));
    }

    #[test]
    fn test_is_static_route() {
        assert!(Router::is_static_route("/api/users"));
        assert!(Router::is_static_route("/hello/world"));
        assert!(!Router::is_static_route("/users/<id>"));
        assert!(!Router::is_static_route("/api/<version>/items/<id:int>"));
    }

    // ========== INTEGRATION TESTS ==========
    #[test]
    fn test_full_request_response_cycle() {
        let app = Bottle::new();

        let handler = Arc::new(|args: &HashMap<String, String>| {
            let default_name = "World".to_string();
            let name = args.get("name").unwrap_or(&default_name);
            let response = format!("Hello, {}!", name);
            Ok(Response::with_body(response))
        });

        app.get("/greet/<name>", handler, None).unwrap();

        let mut req = Request::new(HttpMethod::GET, "/greet/Alice".to_string());
        req.query_string = "extra=param".to_string();

        let resp = app.handle(&req).unwrap();
        assert_eq!(String::from_utf8(resp.body).unwrap(), "Hello, Alice!");
    }

    #[test]
    fn test_multiple_query_params() {
        let mut req = Request::new(HttpMethod::GET, "/search".to_string());
        req.query_string = "q=rust&page=2&sort=name".to_string();

        let params = req.query_params();
        assert_eq!(params.get("q"), Some(&"rust".to_string()));
        assert_eq!(params.get("page"), Some(&"2".to_string()));
        assert_eq!(params.get("sort"), Some(&"name".to_string()));
    }

    #[test]
    fn test_response_finalize_cookies() {
        let mut resp = Response::new();
        let cookie1 = CookieData::new("session".to_string(), "abc123".to_string());
        let cookie2 = CookieData::new("token".to_string(), "xyz789".to_string());

        resp.set_cookie(cookie1);
        resp.set_cookie(cookie2);
        resp.finalize();

        let set_cookie_headers = resp.headers.get_all("Set-Cookie");
        assert_eq!(set_cookie_headers.len(), 2);
    }
}
