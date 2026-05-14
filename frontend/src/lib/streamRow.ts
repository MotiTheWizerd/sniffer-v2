import type { PacketStreamEvent } from "./api";
import type { PacketRow } from "../types";

export function streamPacketToRow(event: PacketStreamEvent, id: number): PacketRow {
  const { source, destination } = formatEndpoints(event);
  const { protocol, info } = describeProtocol(event);
  return {
    id,
    time: formatTime(event.ts_ms),
    interfaceName: event.interface,
    network: event.network?.kind ?? "unknown",
    app: { name: "Unknown", fallback: "unknown" },
    source,
    destination,
    protocol,
    info,
  };
}

function formatTime(tsMs: number): string {
  const date = new Date(tsMs);
  return date.toLocaleTimeString("en-GB", {
    hour12: false,
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    fractionalSecondDigits: 3,
  });
}

function formatEndpoints(event: PacketStreamEvent): { source: string; destination: string } {
  const network = event.network;
  const transport = event.transport;
  const src = network && "src" in network ? network.src : "";
  const dst = network && "dst" in network ? network.dst : "";
  const srcPort = transport && "src_port" in transport ? transport.src_port : undefined;
  const dstPort = transport && "dst_port" in transport ? transport.dst_port : undefined;
  const isIpv6 = network?.kind === "ipv6";
  return {
    source: withPort(src, srcPort, isIpv6),
    destination: withPort(dst, dstPort, isIpv6),
  };
}

function withPort(host: string, port: number | undefined, isIpv6: boolean): string {
  if (port === undefined) return host;
  return isIpv6 ? `[${host}]:${port}` : `${host}:${port}`;
}

function describeProtocol(event: PacketStreamEvent): { protocol: string; info: string } {
  const transport = event.transport;
  if (!transport) {
    if (event.network?.kind === "arp") return { protocol: "ARP", info: "" };
    if (event.network?.kind === "other") {
      return { protocol: `ethertype=0x${event.network.ethertype.toString(16).padStart(4, "0")}`, info: "" };
    }
    return { protocol: "-", info: "" };
  }
  switch (transport.kind) {
    case "tcp":
      return { protocol: "TCP", info: transport.flags.length > 0 ? transport.flags.join(", ") : "-" };
    case "udp":
      return { protocol: "UDP", info: "" };
    case "icmp":
      return { protocol: "ICMP", info: "" };
    case "other":
      return { protocol: `proto=${transport.protocol}`, info: "" };
  }
}
