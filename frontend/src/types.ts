export type Protocol = "tcp" | "udp" | "icmp" | "arp" | "ipv4" | "ipv6";

export const protocolOptions: Protocol[] = ["tcp", "udp", "icmp", "arp", "ipv4", "ipv6"];

export type InterfaceInfo = {
  name: string;
  address: string;
  kind: "wifi" | "wired" | "loopback" | "vpn" | "docker";
  active: boolean;
};

export type AppIdentity = {
  name: string;
  pid?: number;
  icon?: string;
  fallback: "browser" | "terminal" | "system" | "unknown";
};

export type PacketRow = {
  id: number;
  time: string;
  interfaceName: string;
  network: "ipv4" | "ipv6" | "arp";
  app: AppIdentity;
  source: string;
  destination: string;
  protocol: string;
  info: string;
};

export type CaptureFilters = {
  selectedInterface: string;
  protocol: Protocol;
  port: string;
  host: string;
};
