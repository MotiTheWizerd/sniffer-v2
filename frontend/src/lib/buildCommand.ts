import type { Protocol } from "../types";
import { supportsPorts } from "./packetFilter";

export type BuildCommandInput = {
  selectedInterface: string;
  protocol: Protocol;
  port: string;
  host: string;
  count: string;
  hex: boolean;
};

export function buildCommand({
  selectedInterface,
  protocol,
  port,
  host,
  count,
  hex
}: BuildCommandInput): string {
  const parts = [
    "sudo",
    "target/debug/sniffer",
    "capture",
    "--interface",
    selectedInterface,
    "--protocol",
    protocol
  ];

  if (supportsPorts(protocol) && port.trim()) {
    parts.push("--port", port.trim());
  }

  if (host.trim()) {
    parts.push("--host", host.trim());
  }

  if (count.trim()) {
    parts.push("--count", count.trim());
  }

  if (hex) {
    parts.push("--hex", "--hex-bytes", "48");
  }

  return parts.join(" ");
}
