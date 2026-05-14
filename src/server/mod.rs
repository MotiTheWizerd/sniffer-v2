use anyhow::{Context, Result, anyhow};
use pnet::datalink;
use serde::Serialize;
use tiny_http::{Header, Method, Request, Response, Server};

#[derive(Serialize)]
struct InterfaceDto {
    name: String,
    mac: Option<String>,
    addresses: Vec<String>,
    flags: u32,
}

pub fn serve(port: u16) -> Result<()> {
    let addr = format!("127.0.0.1:{port}");
    let server =
        Server::http(&addr).map_err(|err| anyhow!("failed to bind http://{addr}: {err}"))?;
    println!("sniffer serve listening on http://{addr}");

    for request in server.incoming_requests() {
        let route = (request.method().clone(), request.url().to_string());
        let result = match (&route.0, route.1.as_str()) {
            (Method::Get, "/api/interfaces") => respond_interfaces(request),
            _ => respond_not_found(request),
        };

        if let Err(err) = result {
            eprintln!("request failed: {err:#}");
        }
    }

    Ok(())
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

    let body = serde_json::to_string(&payload).context("serialize interfaces")?;
    let response = Response::from_string(body)
        .with_header(header("Content-Type: application/json"))
        .with_header(header("Access-Control-Allow-Origin: *"));
    request.respond(response).context("write response")?;
    Ok(())
}

fn respond_not_found(request: Request) -> Result<()> {
    let response = Response::from_string("not found").with_status_code(404);
    request.respond(response).context("write response")?;
    Ok(())
}

fn header(value: &'static str) -> Header {
    value
        .parse::<Header>()
        .expect("static header literal must parse")
}
