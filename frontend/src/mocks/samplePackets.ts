import type { PacketRow } from "../types";

export const samplePackets: PacketRow[] = [
  {
    id: 1,
    time: "08:42:10.128",
    interfaceName: "wlp2s0",
    network: "ipv4",
    app: {
      name: "Firefox",
      pid: 23841,
      fallback: "browser"
    },
    source: "10.0.0.8:49152",
    destination: "142.250.75.142:443",
    protocol: "TCP",
    info: "ACK, PSH"
  },
  {
    id: 2,
    time: "08:42:10.334",
    interfaceName: "wlp2s0",
    network: "ipv4",
    app: {
      name: "System Resolver",
      pid: 912,
      fallback: "system"
    },
    source: "10.0.0.8:5353",
    destination: "224.0.0.251:5353",
    protocol: "UDP",
    info: "mDNS query"
  },
  {
    id: 3,
    time: "08:42:11.018",
    interfaceName: "wlp2s0",
    network: "ipv4",
    app: {
      name: "Unknown",
      fallback: "unknown"
    },
    source: "10.0.0.1",
    destination: "10.0.0.8",
    protocol: "ICMP",
    info: "Echo reply"
  }
];
