import type { CaptureFilters, PacketRow, Protocol } from "../types";

export function supportsPorts(protocol: Protocol): boolean {
  return protocol === "tcp" || protocol === "udp" || protocol === "ipv4" || protocol === "ipv6";
}

export function packetMatches(packet: PacketRow, filters: CaptureFilters): boolean {
  return (
    packet.interfaceName === filters.selectedInterface &&
    protocolMatches(packet, filters.protocol) &&
    portMatches(packet, filters.port) &&
    hostMatches(packet, filters.host)
  );
}

function protocolMatches(packet: PacketRow, protocol: Protocol): boolean {
  if (protocol === "ipv4" || protocol === "ipv6") {
    return packet.network === protocol;
  }
  return packet.protocol.toLowerCase() === protocol;
}

function portMatches(packet: PacketRow, port: string): boolean {
  if (packet.protocol !== "TCP" && packet.protocol !== "UDP") {
    return true;
  }

  const cleanPort = port.trim();
  if (!cleanPort) {
    return true;
  }

  return endpointPort(packet.source) === cleanPort || endpointPort(packet.destination) === cleanPort;
}

function hostMatches(packet: PacketRow, host: string): boolean {
  const cleanHost = normalizeHost(host);
  if (!cleanHost) {
    return true;
  }

  return (
    normalizeHost(endpointHost(packet.source)) === cleanHost ||
    normalizeHost(endpointHost(packet.destination)) === cleanHost
  );
}

function endpointHost(endpoint: string): string {
  if (endpoint.startsWith("[") && endpoint.includes("]")) {
    return endpoint.slice(1, endpoint.indexOf("]"));
  }

  const lastColon = endpoint.lastIndexOf(":");
  if (lastColon === -1 || endpoint.indexOf(":") !== lastColon) {
    return endpoint;
  }

  return endpoint.slice(0, lastColon);
}

function endpointPort(endpoint: string): string {
  const lastColon = endpoint.lastIndexOf(":");
  if (lastColon === -1) {
    return "";
  }

  return endpoint.slice(lastColon + 1);
}

function normalizeHost(host: string): string {
  return host.trim().replace(/^\[/, "").replace(/\]$/, "");
}
