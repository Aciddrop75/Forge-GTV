// The Forge GTV - Copyright (C) 2026 [TFG]Aciddrop
// SPDX-License-Identifier: GPL-3.0-or-later
// This program comes with ABSOLUTELY NO WARRANTY; see the LICENSE file.

//! The accept loop behind both web listeners (the public player and the admin panel).
//!
//! `axum::serve` sets no limits. A client that opens a connection and then sends its request one byte a minute ("slowloris"),
//! or simply opens thousands of connections, would hold file handles until the process runs out of them, and then Discord, the
//! game queries and the video all fail with it. This loop adds the two cheap defences:
//!
//! * a request's headers must arrive within [`HEADER_TIMEOUT`], otherwise the connection is closed (this also closes
//!   connections that sit idle between two requests for that long; a browser just opens a new one);
//! * at most `max_connections` are open at once; further ones are closed straight away instead of queueing.
//!
//! Only HTTP/1.1 is spoken: that is what browsers use over plain `http://` and what reverse proxies send to a backend.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::connect_info::ConnectInfo;
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use hyper_util::server::conn::auto::Builder;
use hyper_util::service::TowerToHyperService;
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

use crate::util::StopRx;

/// How long a client may take to send the headers of one request.
pub const HEADER_TIMEOUT: Duration = Duration::from_secs(15);
/// Open connections the public player accepts at once (a browser opens a few each; the process has about 1000 file handles).
pub const PLAYER_CONNECTIONS: usize = 400;
/// Open connections the admin panel accepts at once (one person uses it).
pub const PANEL_CONNECTIONS: usize = 32;

/// Serve `router` on `listener` until `stop` fires. Every request carries the peer's address as `ConnectInfo<SocketAddr>`.
pub async fn serve(listener: TcpListener, router: Router, stop: StopRx, max_connections: usize, header_timeout: Duration) {
    let permits = Arc::new(Semaphore::new(max_connections.max(1)));
    let mut tasks = tokio::task::JoinSet::new();
    let mut accept_stop = stop.clone();
    let stopped = async move {
        accept_stop.sleep(Duration::from_secs(86_400 * 365)).await;
    };
    tokio::pin!(stopped);
    loop {
        let (stream, peer): (_, SocketAddr) = tokio::select! {
            _ = &mut stopped => break,
            // finished connections are collected here so the set does not grow for ever
            Some(_) = tasks.join_next(), if !tasks.is_empty() => continue,
            r = listener.accept() => match r {
                Ok(x) => x,
                Err(e) => {
                    // out of file handles or a connection that vanished: wait a moment instead of spinning
                    tracing::warn!("accepting a connection failed: {}", e);
                    tokio::time::sleep(Duration::from_millis(200)).await;
                    continue;
                }
            },
        };
        let Ok(permit) = permits.clone().try_acquire_owned() else {
            drop(stream); // full: refuse this one, keep serving the others
            continue;
        };
        let _ = stream.set_nodelay(true);
        let service = TowerToHyperService::new(router.clone().layer(axum::Extension(ConnectInfo(peer))));
        let mut conn_stop = stop.clone();
        tasks.spawn(async move {
            let _permit = permit;
            let mut builder = Builder::new(TokioExecutor::new()).http1_only();
            builder.http1().timer(TokioTimer::new()).header_read_timeout(header_timeout);
            let conn = builder.serve_connection(TokioIo::new(stream), service);
            tokio::pin!(conn);
            let shutdown = conn_stop.sleep(Duration::from_secs(86_400 * 365));
            tokio::pin!(shutdown);
            tokio::select! {
                _ = conn.as_mut() => {}
                _ = &mut shutdown => {
                    conn.as_mut().graceful_shutdown();
                    let _ = tokio::time::timeout(Duration::from_secs(3), conn.as_mut()).await;
                }
            }
        });
    }
    // stopping: give running requests a moment, then drop whatever is left
    let _ = tokio::time::timeout(Duration::from_secs(4), async { while tasks.join_next().await.is_some() {} }).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Stop;
    use axum::routing::get;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    async fn start(max: usize, timeout: Duration) -> (u16, Stop) {
        let app = Router::new()
            .route("/", get(|| async { "hi" }))
            .route("/me", get(|ConnectInfo(a): ConnectInfo<SocketAddr>| async move { a.ip().to_string() }));
        let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = l.local_addr().unwrap().port();
        let stop = Stop::new();
        tokio::spawn(serve(l, app, stop.rx(), max, timeout));
        (port, stop)
    }

    async fn get_body(port: u16, path: &str) -> String {
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        s.write_all(format!("GET {} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n", path).as_bytes()).await.unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).await.unwrap();
        out
    }

    #[tokio::test]
    async fn serves_requests_and_knows_the_peer_address() {
        let (port, _stop) = start(4, Duration::from_secs(5)).await;
        let r = get_body(port, "/").await;
        assert!(r.starts_with("HTTP/1.1 200") && r.ends_with("hi"), "{}", r);
        assert!(get_body(port, "/me").await.ends_with("127.0.0.1"));
    }

    #[tokio::test]
    async fn a_client_that_never_finishes_its_headers_is_cut_off() {
        let (port, _stop) = start(4, Duration::from_millis(300)).await;
        let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        s.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n").await.unwrap(); // and then nothing
        let mut buf = Vec::new();
        let r = tokio::time::timeout(Duration::from_secs(5), s.read_to_end(&mut buf)).await;
        assert!(r.is_ok(), "the server must close the connection itself");
        // the server is still fine afterwards
        assert!(get_body(port, "/").await.ends_with("hi"));
    }

    #[tokio::test]
    async fn too_many_connections_are_refused_and_room_comes_back() {
        let (port, _stop) = start(2, Duration::from_secs(30)).await;
        let a = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let b = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        tokio::time::sleep(Duration::from_millis(100)).await;
        // the third is accepted by the operating system but closed by the server without an answer
        let mut c = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
        let _ = c.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").await;
        let mut out = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(3), c.read_to_end(&mut out)).await;
        assert!(out.is_empty(), "{:?}", String::from_utf8_lossy(&out));
        drop((a, b));
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(get_body(port, "/").await.ends_with("hi"), "a closed connection frees its place");
    }
}
