# sniffer

A small Rust CLI for local development packet sniffing.

This is intended for your own machine, interfaces, and applications. It opens a
raw capture socket, summarizes Ethernet/IP/TCP/UDP/ICMP traffic, and supports a
few practical filters so you can quickly inspect what a local app is doing.

## Usage

List interfaces:

```sh
cargo run -- interfaces
```

Capture 10 TCP packets from an interface:

```sh
cargo build
sudo target/debug/sniffer capture --interface wlp2s0 --protocol tcp --count 10
```

Capture traffic for a host:

```sh
sudo target/debug/sniffer capture --interface wlp2s0 --host 192.168.1.20
```

Capture traffic for a port and print a short payload preview:

```sh
sudo target/debug/sniffer capture --interface wlp2s0 --port 443 --hex --hex-bytes 32
```

Use the interface name from `cargo run -- interfaces`. On many Linux machines
Wi-Fi is named something like `wlp2s0` instead of the older `wlan0`.

## GUI

The React GUI lives in `frontend/`. It currently provides a capture command
builder and packet table shell that we can wire to live Rust output next.

```sh
cd frontend
npm install
npm run dev
```

Open `http://127.0.0.1:5173/`.

## Permissions

On Linux, capture usually needs root or raw socket capabilities:

```sh
cargo build
sudo setcap cap_net_raw,cap_net_admin=eip target/debug/sniffer
target/debug/sniffer capture --interface wlan0 --protocol tcp
```

If capabilities are not available or do not work for your setup, run the capture
binary with `sudo`.

Prefer `sudo target/debug/sniffer ...` over `sudo cargo run ...`. Some systems
use a restricted `sudo` PATH, so `sudo` may not be able to find the `cargo`
binary even though your normal shell can.

## Current Scope

- Ethernet frame parsing
- IPv4 and IPv6 summaries
- TCP, UDP, and ICMP summaries
- filters for protocol, port, host, and packet count
- optional payload hex preview

Good next additions would be DNS decoding, HTTP request-line detection, JSONL
output, and saving captures to a file.
