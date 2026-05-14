mod sse;
mod state;

use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use anyhow::{Context, Result, anyhow};
use pnet::datalink;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use crate::bus::PacketBus;
use crate::capture::CaptureSession;
use crate::cli::CaptureArgs;

use self::sse::{SseReader, SseSink};
use self::state::{ActiveCapture, ServerState};

pub fn serve(port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let server =
        Server::http(&addr).map_err(|err| anyhow!("failed to bind http://{addr}: {err}"))?;
    println!("sniffer serve listening on http://{addr}");

    let state = Arc::new(ServerState::new());

    for request in server.incoming_requests() {
        let state = Arc::clone(&state);
        thread::spawn(move || dispatch(request, state));
    }

    Ok(())
}

fn dispatch(request: Request, state: Arc<ServerState>) {
    let method = request.method().clone();
    let url = request.url().to_string();
    let result = match (&method, url.as_str()) {
        (Method::Get, "/api/interfaces") => respond_interfaces(request),
        (Method::Post, "/api/capture") => start_capture(request, state),
        (Method::Delete, "/api/capture") => stop_capture(request, state),
        (Method::Get, "/api/capture/stream") => stream_capture(request, state),
        _ => respond_not_found(request),
    };

    if let Err(err) = result {
        eprintln!("request failed: {err:#}");
    }
}

#[derive(Serialize)]
struct InterfaceDto {
    name: String,
    mac: Option<String>,
    addresses: Vec<String>,
    flags: u32,
}

fn respond_interfaces(request: Request) -> Result<()> {
    let payload: Vec<InterfaceDto> = datalink::interfaces()
        .into_iter()
        .map(|iface| InterfaceDto {
            name: iface.name,
            mac: iface.mac.map(|mac| mac.to_string()),
            addresses: iface.ips.iter().map(|ip| ip.to_string()).collect(),
            flags: iface.flags,
        })
        .collect();

    respond_json(request, 200, &payload)
}

#[derive(Deserialize)]
struct CaptureRequest {
    interface: String,
    protocol: Option<String>,
    port: Option<u16>,
    host: Option<String>,
    promisc: Option<bool>,
}

fn start_capture(mut request: Request, state: Arc<ServerState>) -> Result<()> {
    let mut body = String::new();
    request
        .as_reader()
        .read_to_string(&mut body)
        .context("read request body")?;

    let req: CaptureRequest = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(err) => {
            return respond_json(
                request,
                400,
                &json!({ "error": format!("invalid JSON: {err}") }),
            );
        }
    };

    let host: Option<IpAddr> = match req.host.as_deref() {
        Some(h) if !h.is_empty() => match h.parse() {
            Ok(addr) => Some(addr),
            Err(err) => {
                return respond_json(
                    request,
                    400,
                    &json!({ "error": format!("invalid host: {err}") }),
                );
            }
        },
        _ => None,
    };

    let args = CaptureArgs {
        interface: req.interface.clone(),
        protocol: req.protocol,
        port: req.port,
        host,
        count: None,
        promisc: req.promisc.unwrap_or(false),
        hex: false,
        hex_bytes: 64,
        json: false,
        timeout_ms: 1000,
    };

    let mut guard = state.active.lock().unwrap();
    if guard.is_some() {
        drop(guard);
        return respond_json(
            request,
            409,
            &json!({ "error": "capture already running" }),
        );
    }

    if datalink::interfaces().iter().all(|i| i.name != args.interface) {
        drop(guard);
        return respond_json(
            request,
            404,
            &json!({ "error": format!("interface not found: {}", args.interface) }),
        );
    }

    let stop = Arc::new(AtomicBool::new(false));
    let mut bus = PacketBus::new();
    bus.register(Box::new(SseSink::new(Arc::clone(&state))));

    let session = CaptureSession::new(args, bus).with_stop_signal(Arc::clone(&stop));
    let interface_name = req.interface.clone();
    let thread = thread::spawn(move || {
        if let Err(err) = session.run() {
            eprintln!("capture thread error: {err:#}");
        }
    });

    *guard = Some(ActiveCapture {
        interface: interface_name.clone(),
        stop,
        thread,
    });
    drop(guard);

    respond_json(
        request,
        201,
        &json!({ "status": "started", "interface": interface_name }),
    )
}

fn stop_capture(request: Request, state: Arc<ServerState>) -> Result<()> {
    let active = {
        let mut guard = state.active.lock().unwrap();
        guard.take()
    };

    match active {
        Some(capture) => {
            capture.stop.store(true, Ordering::Relaxed);
            let _ = capture.thread.join();
            respond_json(request, 200, &json!({ "status": "stopped" }))
        }
        None => respond_json(request, 404, &json!({ "error": "no active capture" })),
    }
}

fn stream_capture(request: Request, state: Arc<ServerState>) -> Result<()> {
    let receiver = state.subscribe();
    let reader = SseReader::new(receiver);

    let response = Response::new(
        StatusCode(200),
        vec![
            header("Content-Type: text/event-stream"),
            header("Cache-Control: no-cache"),
            header("Connection: keep-alive"),
            header("Access-Control-Allow-Origin: *"),
        ],
        reader,
        None,
        None,
    );

    request.respond(response).context("send sse response")
}

fn respond_json<T: Serialize>(request: Request, status: u16, value: &T) -> Result<()> {
    let body = serde_json::to_string(value).context("serialize response")?;
    let response = Response::from_string(body)
        .with_status_code(status)
        .with_header(header("Content-Type: application/json"))
        .with_header(header("Access-Control-Allow-Origin: *"));
    request.respond(response).context("send response")
}

fn respond_not_found(request: Request) -> Result<()> {
    let response = Response::from_string("not found").with_status_code(404);
    request.respond(response).context("send response")?;
    Ok(())
}

fn header(value: &'static str) -> Header {
    value
        .parse::<Header>()
        .expect("static header literal must parse")
}
