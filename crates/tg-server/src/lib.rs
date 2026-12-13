//! Loopback HTTP streaming server (F4).
//!
//! The player in the app does not read the Rust core directly: it asks a small
//! HTTP server bound to `127.0.0.1` on an ephemeral port, protected by a bearer
//! token, and streams the response. Keeping the transport in-process means no
//! file descriptor, no `FileProvider` and no `content://` grant is needed to
//! play a decrypted file.
//!
//! The server is a thin shell over `tg-stream`: the range header becomes a
//! [`ResponsePlan`], and each [`ChunkRead`] is fetched from [`Content`] and only
//! the requested slice is sent. Responses are streamed chunk by chunk, so a
//! 2 GB file with a full-range request never sits in memory.
//!
//! [`Content`] is the only I/O boundary. A Telegram-backed implementation lands
//! with the transport in F7; the rules here are testable against an in-memory
//! map.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::Path as FsPath;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tg_chunk::{Manifest, PartEntry, MANIFEST_VERSION};
use tg_crypto::ChunkReader;
use tg_stream::{plan_response, ChunkRead, STATUS_RANGE_NOT_SATISFIABLE};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;

/// Where the server binds by default: loopback, ephemeral port.
pub const LOOPBACK: &str = "127.0.0.1:0";

/// Errors from the streaming server.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// The requested file id is not in the library.
    #[error("unknown file: {0}")]
    UnknownFile(String),
    /// The content source failed.
    #[error("content unavailable: {0}")]
    Content(String),
    /// The manifest could not be read or validated.
    #[error("invalid manifest: {0}")]
    Manifest(#[from] tg_chunk::ChunkError),
    /// An I/O operation failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

/// The plaintext bytes behind one file id.
///
/// Implementations are called once per chunk: the server reads one chunk at a
/// time and streams it, so a slow source back-pressures the response instead of
/// buffering it.
pub trait Content: Send + Sync + 'static {
    /// The manifest for a file id.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::UnknownFile`] when the id is not known.
    fn manifest(&self, id: &str) -> Result<Manifest, ServerError>;

    /// The plaintext bytes of one chunk.
    ///
    /// `read_start`..`read_end` are the file offsets the chunk covers; the
    /// returned vector must be exactly `read_end - read_start` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Content`] when the chunk cannot be produced.
    fn chunk(
        &self,
        id: &str,
        read_start: u64,
        read_end: u64,
        part_index: u32,
        chunk_index: u32,
    ) -> Result<Vec<u8>, ServerError>;
}

/// One local envelope file registered under an id.
struct Entry {
    reader: ChunkReader,
    manifest: Manifest,
}

/// Serves envelopes that already sit on the device.
///
/// This is the local counterpart of the Telegram-backed source: the player can
/// stream a downloaded file without a network round trip. Each file is one
/// part, because it is not waiting to be uploaded; the manifest exists so
/// `tg-stream` can plan ranges.
pub struct FileContent {
    entries: HashMap<String, Entry>,
}

impl FileContent {
    /// An empty source.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    /// Registers an envelope file.
    ///
    /// `sha256` is the plaintext digest the caller recorded for the file; the
    /// header supplies the size and chunk geometry.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Content`] when the file cannot be opened or its
    /// header does not authenticate.
    pub fn add(
        &mut self,
        id: &str,
        path: &FsPath,
        key: &tg_crypto::Key,
        name: &str,
        sha256: &str,
    ) -> Result<(), ServerError> {
        let reader = ChunkReader::open(path, key)
            .map_err(|error| ServerError::Content(error.to_string()))?;
        let size = reader.plaintext_len();
        let manifest = Manifest {
            version: MANIFEST_VERSION,
            name: name.to_owned(),
            size,
            part_size: size.max(1),
            sha256: sha256.to_owned(),
            parts: vec![PartEntry {
                index: 0,
                size,
                sha256: sha256.to_owned(),
            }],
        };
        self.entries
            .insert(id.to_owned(), Entry { reader, manifest });
        Ok(())
    }

    /// Number of registered files.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether no file is registered.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for FileContent {
    fn default() -> Self {
        Self::new()
    }
}

impl Content for FileContent {
    fn manifest(&self, id: &str) -> Result<Manifest, ServerError> {
        self.entries
            .get(id)
            .map(|entry| entry.manifest.clone())
            .ok_or_else(|| ServerError::UnknownFile(id.to_owned()))
    }

    fn chunk(
        &self,
        id: &str,
        read_start: u64,
        read_end: u64,
        _part_index: u32,
        _chunk_index: u32,
    ) -> Result<Vec<u8>, ServerError> {
        let entry = self
            .entries
            .get(id)
            .ok_or_else(|| ServerError::UnknownFile(id.to_owned()))?;
        entry
            .reader
            .read_range(read_start, read_end)
            .map_err(|error| ServerError::Content(error.to_string()))
    }
}

/// Server configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Bearer token every request must present. An empty token rejects all
    /// requests; it never disables authentication.
    pub token: String,
    /// Bind address. The default is [`LOOPBACK`].
    pub bind: SocketAddr,
}

impl Config {
    /// A loopback server on an ephemeral port.
    pub fn loopback(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            bind: LOOPBACK.parse().expect("valid loopback address"),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self::loopback(String::new())
    }
}

#[derive(Clone)]
struct AppState {
    content: Arc<dyn Content>,
    token: String,
    bind: SocketAddr,
}

/// The loopback streaming server.
pub struct Server {
    state: AppState,
}

impl Server {
    /// Wraps a content source.
    pub fn new<C: Content>(content: C, config: Config) -> Self {
        Self {
            state: AppState {
                content: Arc::new(content),
                token: config.token,
                bind: config.bind,
            },
        }
    }

    /// The router, for embedding or for in-process tests.
    pub fn router(&self) -> Router {
        Router::new()
            .route("/health", get(health))
            .route("/files/{id}", get(serve_file).head(serve_head))
            .route("/files/{id}/", get(serve_file).head(serve_head))
            .with_state(self.state.clone())
    }

    /// Binds the configured address without serving yet.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Io`] when the address cannot be bound.
    pub async fn bind(&self) -> Result<TcpListener, ServerError> {
        TcpListener::bind(self.state.bind).await.map_err(Into::into)
    }

    /// Binds and serves until the runtime stops.
    ///
    /// # Errors
    ///
    /// Returns [`ServerError::Io`] when binding or serving fails.
    pub async fn run(&self) -> Result<(), ServerError> {
        let listener = self.bind().await?;
        axum::serve(listener, self.router()).await?;
        Ok(())
    }
}

fn authorized(token: &str, headers: &HeaderMap) -> bool {
    if token.is_empty() {
        return false;
    }
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|presented| presented == token)
}

async fn health(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if !authorized(&state.token, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    (StatusCode::OK, "ok").into_response()
}

async fn serve_file(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !authorized(&state.token, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let manifest = match state.content.manifest(&id) {
        Ok(manifest) => manifest,
        Err(ServerError::UnknownFile(_)) => return StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let plan = plan_response(
        &manifest,
        headers
            .get(header::RANGE)
            .and_then(|value| value.to_str().ok()),
    );
    if plan.status == STATUS_RANGE_NOT_SATISFIABLE {
        return range_not_satisfiable(plan.content_range);
    }

    let body = stream_body(state.content.clone(), id, plan.reads);
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::from_u16(plan.status).unwrap_or(StatusCode::OK);
    apply_headers(
        response.headers_mut(),
        &plan.content_length.to_string(),
        plan.content_range,
    );
    response
}

async fn serve_head(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if !authorized(&state.token, &headers) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let manifest = match state.content.manifest(&id) {
        Ok(manifest) => manifest,
        Err(ServerError::UnknownFile(_)) => return StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            return (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
        }
    };
    let plan = plan_response(
        &manifest,
        headers
            .get(header::RANGE)
            .and_then(|value| value.to_str().ok()),
    );
    if plan.status == STATUS_RANGE_NOT_SATISFIABLE {
        return range_not_satisfiable(plan.content_range);
    }
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::from_u16(plan.status).unwrap_or(StatusCode::OK);
    apply_headers(
        response.headers_mut(),
        &plan.content_length.to_string(),
        plan.content_range,
    );
    response
}

fn range_not_satisfiable(content_range: Option<String>) -> Response {
    let mut response = StatusCode::RANGE_NOT_SATISFIABLE.into_response();
    if let Some(content_range) = content_range {
        apply_headers(response.headers_mut(), "0", Some(content_range));
    }
    response
}

fn apply_headers(out: &mut HeaderMap, content_length: &str, content_range: Option<String>) {
    out.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Ok(value) = HeaderValue::from_str(content_length) {
        out.insert(header::CONTENT_LENGTH, value);
    }
    if let Some(content_range) = content_range {
        if let Ok(value) = HeaderValue::from_str(&content_range) {
            out.insert(header::CONTENT_RANGE, value);
        }
    }
}

fn stream_body(content: Arc<dyn Content>, id: String, reads: Vec<ChunkRead>) -> Body {
    let (sender, receiver) = mpsc::channel::<Result<axum::body::Bytes, std::io::Error>>(2);
    tokio::spawn(async move {
        for read in reads {
            let len = read.read_end - read.read_start;
            let chunk = content
                .chunk(
                    &id,
                    read.read_start,
                    read.read_end,
                    read.part_index,
                    read.chunk_index,
                )
                .and_then(|bytes| {
                    if bytes.len() as u64 != len {
                        return Err(ServerError::Content(format!(
                            "chunk {}: expected {len} bytes, got {}",
                            read.chunk_index,
                            bytes.len()
                        )));
                    }
                    Ok(bytes)
                });
            let bytes = match chunk {
                Ok(bytes) => bytes,
                Err(error) => {
                    let message = error.to_string();
                    let _ = sender.send(Err(std::io::Error::other(message))).await;
                    return;
                }
            };
            let start = (read.send_start - read.read_start) as usize;
            let end = (read.send_end - read.read_start) as usize;
            if sender
                .send(Ok(axum::body::Bytes::copy_from_slice(&bytes[start..end])))
                .await
                .is_err()
            {
                return;
            }
        }
    });
    Body::from_stream(ReceiverStream::new(receiver))
}

/// Reads a response body fully, for tests and for small responses.
///
/// # Errors
///
/// Returns the body error as a string when the stream fails.
pub async fn read_body(response: Response) -> Result<Vec<u8>, String> {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .map_err(|error| error.to_string())?;
    Ok(bytes.to_vec())
}

/// Builds an authenticated GET request, for tests.
pub fn get_request(uri: &str, token: &str, range: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if !token.is_empty() {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    if let Some(range) = range {
        builder = builder.header(header::RANGE, range);
    }
    builder.body(Body::empty()).expect("valid request")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tg_chunk::{Manifest, PartEntry};
    use tower::ServiceExt;

    const TOKEN: &str = "test-token";

    struct Memory {
        manifests: HashMap<String, Manifest>,
        chunks: HashMap<String, Vec<u8>>,
        fail: Option<&'static str>,
    }

    impl Memory {
        fn new(manifest: Manifest, data: Vec<u8>) -> Self {
            let id = "file-1".to_owned();
            let mut manifests = HashMap::new();
            manifests.insert(id.clone(), manifest);
            let mut chunks = HashMap::new();
            chunks.insert(id, data);
            Self {
                manifests,
                chunks,
                fail: None,
            }
        }
    }

    impl Content for Memory {
        fn manifest(&self, id: &str) -> Result<Manifest, ServerError> {
            if let Some(fail) = self.fail {
                if fail == id {
                    return Err(ServerError::Content(format!("cannot read {id}")));
                }
            }
            self.manifests
                .get(id)
                .cloned()
                .ok_or_else(|| ServerError::UnknownFile(id.to_owned()))
        }

        fn chunk(
            &self,
            id: &str,
            read_start: u64,
            read_end: u64,
            _part_index: u32,
            _chunk_index: u32,
        ) -> Result<Vec<u8>, ServerError> {
            if let Some(fail) = self.fail {
                if fail == id {
                    return Err(ServerError::Content(format!("cannot read {id}")));
                }
            }
            let data = self
                .chunks
                .get(id)
                .ok_or_else(|| ServerError::UnknownFile(id.to_owned()))?;
            let start = read_start as usize;
            let end = (read_end as usize).min(data.len());
            Ok(data[start..end].to_vec())
        }
    }

    fn manifest(size: u64, part_size: u64) -> Manifest {
        let part_count = size.div_ceil(part_size).max(1);
        let mut parts = Vec::new();
        for index in 0..part_count {
            let start = index * part_size;
            let end = (start + part_size).min(size);
            parts.push(PartEntry {
                index: u32::try_from(index).expect("small"),
                size: end - start,
                sha256: "a".repeat(64),
            });
        }
        Manifest {
            version: tg_chunk::MANIFEST_VERSION,
            name: "clip.mp4".to_owned(),
            size,
            part_size,
            sha256: "b".repeat(64),
            parts,
        }
    }

    fn data(size: usize) -> Vec<u8> {
        (0..size).map(|i| (i % 251) as u8).collect()
    }

    fn router() -> Router {
        let source = Memory::new(
            manifest(8 * 1024 * 1024, 4 * 1024 * 1024),
            data(8 * 1024 * 1024),
        );
        Server::new(source, Config::loopback(TOKEN)).router()
    }

    async fn body_of(response: Response) -> Vec<u8> {
        read_body(response).await.expect("body")
    }

    fn value(response: &Response, name: header::HeaderName) -> Option<String> {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    }

    #[tokio::test]
    async fn health_requires_the_token() {
        let response = router()
            .clone()
            .oneshot(get_request("/health", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_of(response).await, b"ok");
    }

    #[tokio::test]
    async fn missing_token_is_unauthorized() {
        let response = router()
            .oneshot(get_request("/files/file-1", "", None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn wrong_token_is_unauthorized() {
        let response = router()
            .oneshot(get_request("/files/file-1", "nope", None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn unknown_file_is_not_found() {
        let response = router()
            .oneshot(get_request("/files/nope", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn full_request_streams_the_whole_file() {
        let response = router()
            .oneshot(get_request("/files/file-1", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            value(&response, header::CONTENT_LENGTH).as_deref(),
            Some("8388608")
        );
        assert_eq!(
            value(&response, header::ACCEPT_RANGES).as_deref(),
            Some("bytes")
        );
        assert_eq!(body_of(response).await, data(8 * 1024 * 1024));
    }

    #[tokio::test]
    async fn range_request_returns_partial_content() {
        let response = router()
            .oneshot(get_request("/files/file-1", TOKEN, Some("bytes=100-199")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            value(&response, header::CONTENT_RANGE).as_deref(),
            Some("bytes 100-199/8388608")
        );
        assert_eq!(
            value(&response, header::CONTENT_LENGTH).as_deref(),
            Some("100")
        );
        let expected = data(8 * 1024 * 1024)[100..200].to_vec();
        assert_eq!(body_of(response).await, expected);
    }

    #[tokio::test]
    async fn suffix_range_starts_at_size_minus_n() {
        let response = router()
            .oneshot(get_request("/files/file-1", TOKEN, Some("bytes=-50")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            value(&response, header::CONTENT_RANGE).as_deref(),
            Some("bytes 8388558-8388607/8388608")
        );
        let all = data(8 * 1024 * 1024);
        assert_eq!(body_of(response).await, all[all.len() - 50..].to_vec());
    }

    #[tokio::test]
    async fn range_spanning_chunks_is_reassembled_in_order() {
        let response = router()
            .oneshot(get_request(
                "/files/file-1",
                TOKEN,
                Some("bytes=4194300-4194319"),
            ))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(
            value(&response, header::CONTENT_LENGTH).as_deref(),
            Some("20")
        );
        let all = data(8 * 1024 * 1024);
        assert_eq!(body_of(response).await, all[4_194_300..4_194_320].to_vec());
    }

    #[tokio::test]
    async fn unsatisfiable_range_is_416() {
        let response = router()
            .oneshot(get_request("/files/file-1", TOKEN, Some("bytes=99999999-")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(
            value(&response, header::CONTENT_RANGE).as_deref(),
            Some("bytes */8388608")
        );
    }

    #[tokio::test]
    async fn head_reports_headers_without_a_body() {
        let response = router()
            .oneshot(
                Request::builder()
                    .method(Method::HEAD)
                    .uri("/files/file-1")
                    .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            value(&response, header::CONTENT_LENGTH).as_deref(),
            Some("8388608")
        );
        assert_eq!(body_of(response).await, Vec::<u8>::new());
    }

    #[tokio::test]
    async fn empty_file_is_a_zero_length_200() {
        let source = Memory::new(manifest(0, 4 * 1024 * 1024), Vec::new());
        let response = Server::new(source, Config::loopback(TOKEN))
            .router()
            .oneshot(get_request("/files/file-1", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            value(&response, header::CONTENT_LENGTH).as_deref(),
            Some("0")
        );
        assert_eq!(body_of(response).await, Vec::<u8>::new());
    }

    #[tokio::test]
    async fn empty_file_with_a_range_is_416() {
        let source = Memory::new(manifest(0, 4 * 1024 * 1024), Vec::new());
        let response = Server::new(source, Config::loopback(TOKEN))
            .router()
            .oneshot(get_request("/files/file-1", TOKEN, Some("bytes=0-0")))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::RANGE_NOT_SATISFIABLE);
    }

    #[tokio::test]
    async fn short_chunk_is_a_stream_error() {
        let source = Memory::new(manifest(100, 100), vec![0u8; 99]);
        let response = Server::new(source, Config::loopback(TOKEN))
            .router()
            .oneshot(get_request("/files/file-1", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        assert!(read_body(response).await.is_err());
    }

    #[tokio::test]
    async fn manifest_failure_is_500() {
        let mut source = Memory::new(manifest(10, 10), vec![0u8; 10]);
        source.fail = Some("file-1");
        let response = Server::new(source, Config::loopback(TOKEN))
            .router()
            .oneshot(get_request("/files/file-1", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn token_in_the_query_string_is_not_accepted() {
        let response = router()
            .oneshot(get_request("/files/file-1?token=test-token", "", None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn bind_is_loopback_and_ephemeral() {
        let source = Memory::new(manifest(10, 10), vec![0u8; 10]);
        let server = Server::new(source, Config::loopback(TOKEN));
        let listener = server.bind().await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        assert!(addr.ip().is_loopback());
        assert_ne!(addr.port(), 0);
    }

    #[tokio::test]
    async fn serves_over_a_real_socket() {
        let source = Memory::new(manifest(1_000, 1_000), data(1_000));
        let server = Server::new(source, Config::loopback(TOKEN));
        let listener = server.bind().await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = server.router();
        tokio::spawn(async move {
            axum::serve(listener, router).await.expect("serve");
        });

        let response = reqwest_get(addr, TOKEN, None).await;
        assert_eq!(response, data(1_000));
    }

    async fn reqwest_get(addr: SocketAddr, token: &str, range: Option<&str>) -> Vec<u8> {
        let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
        let mut request = format!(
            "GET /files/file-1 HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\n"
        );
        if let Some(range) = range {
            request.push_str(&format!("Range: {range}\r\n"));
        }
        request.push_str("Connection: close\r\n\r\n");
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        stream
            .write_all(request.as_bytes())
            .await
            .expect("write request");
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).await.expect("read response");
        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("header terminator");
        raw[split + 4..].to_vec()
    }

    fn temp_envelope(name: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let index = COUNTER.fetch_add(1, Ordering::Relaxed);
        let mut path = std::env::temp_dir();
        path.push(format!(
            "tg-server-{}-{name}-{index}.env",
            std::process::id()
        ));
        path
    }

    fn sealed_file(
        plaintext: &[u8],
        chunk_size: u32,
    ) -> (std::path::PathBuf, tg_crypto::Key, String) {
        let key = tg_crypto::Key::generate();
        let sealed = tg_crypto::seal_with_chunk_size(plaintext, &key, chunk_size).unwrap();
        let path = temp_envelope("serve");
        std::fs::write(&path, sealed).unwrap();
        let sha256 = tg_chunk::sha256_hex(plaintext);
        (path, key, sha256)
    }

    #[tokio::test]
    async fn file_content_streams_a_range_over_a_socket() {
        let data: Vec<u8> = (0..1_000u32).map(|index| (index % 251) as u8).collect();
        let (path, key, sha256) = sealed_file(&data, 64);
        let mut content = FileContent::new();
        // `reqwest_get` asks for /files/file-1.
        content
            .add("file-1", &path, &key, "local.bin", &sha256)
            .unwrap();
        assert_eq!(content.len(), 1);
        assert!(!content.is_empty());

        let server = Server::new(content, Config::loopback(TOKEN));
        let listener = server.bind().await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let router = server.router();
        tokio::spawn(async move {
            axum::serve(listener, router).await.expect("serve");
        });

        assert_eq!(reqwest_get(addr, TOKEN, None).await, data);
        assert_eq!(
            reqwest_get(addr, TOKEN, Some("bytes=100-199")).await,
            data[100..200]
        );
        assert_eq!(
            reqwest_get(addr, TOKEN, Some("bytes=-50")).await,
            data[950..1_000]
        );

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn file_content_reports_an_unknown_id() {
        let server = Server::new(FileContent::new(), Config::loopback(TOKEN));
        let response = server
            .router()
            .oneshot(get_request("/files/nope", TOKEN, None))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[test]
    fn file_content_builds_a_single_part_manifest() {
        let data = vec![7u8; 500];
        let (path, key, sha256) = sealed_file(&data, 64);
        let mut content = FileContent::new();
        content
            .add("local-1", &path, &key, "local.bin", &sha256)
            .unwrap();

        let manifest = content.manifest("local-1").unwrap();
        assert_eq!(manifest.size, 500);
        assert_eq!(manifest.parts.len(), 1);
        assert_eq!(manifest.parts[0].size, 500);
        assert_eq!(manifest.sha256, sha256);
        assert!(manifest.verify().is_ok());

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn file_content_reads_one_chunk_directly() {
        let data: Vec<u8> = (0..300u32).map(|index| (index % 251) as u8).collect();
        let (path, key, sha256) = sealed_file(&data, 64);
        let mut content = FileContent::new();
        content
            .add("local-1", &path, &key, "local.bin", &sha256)
            .unwrap();

        assert_eq!(content.chunk("local-1", 0, 64, 0, 0).unwrap(), data[0..64]);
        assert_eq!(
            content.chunk("local-1", 64, 128, 0, 1).unwrap(),
            data[64..128]
        );
        assert_eq!(
            content.chunk("local-1", 256, 300, 0, 4).unwrap(),
            data[256..300]
        );

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn file_content_rejects_a_wrong_key() {
        let data = vec![1u8; 128];
        let (path, key, sha256) = sealed_file(&data, 64);
        let other = tg_crypto::Key::generate();
        let mut content = FileContent::new();
        content
            .add("local-1", &path, &other, "local.bin", &sha256)
            .unwrap();

        assert!(matches!(
            content.chunk("local-1", 0, 64, 0, 0),
            Err(ServerError::Content(_))
        ));
        // The real key reads it.
        let mut content = FileContent::new();
        content
            .add("local-1", &path, &key, "local.bin", &sha256)
            .unwrap();
        assert_eq!(content.chunk("local-1", 0, 64, 0, 0).unwrap(), data[0..64]);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn file_content_rejects_a_bad_envelope() {
        let path = temp_envelope("bad");
        std::fs::write(&path, b"not an envelope").unwrap();
        let key = tg_crypto::Key::generate();
        let mut content = FileContent::new();
        assert!(matches!(
            content.add("local-1", &path, &key, "local.bin", &"a".repeat(64)),
            Err(ServerError::Content(_))
        ));
        assert!(content.is_empty());

        let _ = std::fs::remove_file(path);
    }
}
