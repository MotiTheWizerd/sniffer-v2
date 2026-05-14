import type { CaptureFilters } from "../types";

export type InterfaceDto = {
  name: string;
  mac: string | null;
  addresses: string[];
  flags: number;
};

export async function fetchInterfaces(): Promise<InterfaceDto[]> {
  const response = await fetch("/api/interfaces");
  if (!response.ok) {
    throw new Error(`GET /api/interfaces failed: ${response.status} ${response.statusText}`);
  }
  return response.json();
}

export type StartCaptureBody = {
  interface: string;
  protocol?: string;
  port?: number;
  host?: string;
  promisc?: boolean;
};

export type StartCaptureResponse = {
  status: "started";
  interface: string;
};

export type ApiError = {
  error: string;
};

export async function startCapture(filters: CaptureFilters): Promise<StartCaptureResponse> {
  const body: StartCaptureBody = {
    interface: filters.selectedInterface,
    protocol: filters.protocol,
  };
  const port = filters.port.trim();
  if (port) {
    const parsed = Number.parseInt(port, 10);
    if (Number.isFinite(parsed) && parsed >= 0 && parsed <= 65535) {
      body.port = parsed;
    }
  }
  const host = filters.host.trim();
  if (host) {
    body.host = host;
  }

  const response = await fetch("/api/capture", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
  if (!response.ok) {
    const err = (await response.json().catch(() => ({}))) as Partial<ApiError>;
    throw new Error(err.error ?? `POST /api/capture failed: ${response.status}`);
  }
  return response.json();
}

export async function stopCapture(): Promise<void> {
  await fetch("/api/capture", { method: "DELETE" }).catch(() => {});
}

export type NetworkEvent =
  | { kind: "ipv4"; src: string; dst: string }
  | { kind: "ipv6"; src: string; dst: string }
  | { kind: "arp" }
  | { kind: "other"; ethertype: number };

export type TransportEvent =
  | { kind: "tcp"; src_port: number; dst_port: number; flags: string[] }
  | { kind: "udp"; src_port: number; dst_port: number }
  | { kind: "icmp" }
  | { kind: "other"; protocol: number };

export type PacketStreamEvent = {
  kind: "packet";
  ts_ms: number;
  interface: string;
  len: number;
  network?: NetworkEvent;
  transport?: TransportEvent;
};

export type StreamEvent =
  | PacketStreamEvent
  | { kind: "started"; interface: string }
  | { kind: "stopped" }
  | { kind: "error"; message: string };
