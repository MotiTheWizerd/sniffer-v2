import type { CaptureFilters, PacketRow, Protocol } from "../types";

export function makePreviewPacket(id: number, filters: CaptureFilters): PacketRow {
  const now = new Date();
  const cleanPort = filters.port.trim() || defaultPort(filters.protocol);
  const cleanHost = filters.host.trim();
  const templates = previewTemplates(filters.selectedInterface, filters.protocol, cleanPort, cleanHost);
  const packet = templates[id % templates.length];

  return {
    id,
    time: now.toLocaleTimeString("en-GB", {
      hour12: false,
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
      fractionalSecondDigits: 3
    }),
    ...packet
  };
}

function previewTemplates(
  selectedInterface: string,
  protocol: Protocol,
  port: string,
  host: string
): Array<Omit<PacketRow, "id" | "time">> {
  const localHost = interfaceHost(selectedInterface, protocol);
  const remoteHost = host || defaultRemoteHost(protocol);
  const interfaceName = selectedInterface;

  if (protocol === "udp") {
    return [
      {
        interfaceName,
        network: "ipv4",
        app: {
          name: "System Resolver",
          pid: 912,
          fallback: "system"
        },
        source: `${localHost}:5353`,
        destination: host ? `${remoteHost}:${port}` : "224.0.0.251:5353",
        protocol: "UDP",
        info: "mDNS query"
      },
      {
        interfaceName,
        network: "ipv4",
        app: {
          name: "Firefox",
          pid: 23841,
          fallback: "browser"
        },
        source: `${localHost}:57342`,
        destination: `${remoteHost}:${port}`,
        protocol: "UDP",
        info: "DNS query"
      }
    ];
  }

  if (protocol === "icmp") {
    return [
      {
        interfaceName,
        network: "ipv4",
        app: {
          name: "ping",
          pid: 29120,
          fallback: "terminal"
        },
        source: localHost,
        destination: remoteHost,
        protocol: "ICMP",
        info: "Echo request"
      },
      {
        interfaceName,
        network: "ipv4",
        app: {
          name: "Unknown",
          fallback: "unknown"
        },
        source: remoteHost,
        destination: localHost,
        protocol: "ICMP",
        info: "Echo reply"
      }
    ];
  }

  if (protocol === "arp") {
    return [
      {
        interfaceName,
        network: "arp",
        app: {
          name: "Kernel",
          fallback: "system"
        },
        source: localHost,
        destination: remoteHost,
        protocol: "ARP",
        info: "Who has gateway"
      }
    ];
  }

  return [
    {
      interfaceName,
      network: protocol === "ipv6" ? "ipv6" : "ipv4",
      app: {
        name: "Firefox",
        pid: 23841,
        fallback: "browser"
      },
      source: `${localHost}:49152`,
      destination: `${remoteHost}:${port}`,
      protocol: protocol === "ipv4" || protocol === "ipv6" ? "TCP" : protocol.toUpperCase(),
      info: "ACK, PSH"
    },
    {
      interfaceName,
      network: protocol === "ipv6" ? "ipv6" : "ipv4",
      app: {
        name: "Firefox",
        pid: 23841,
        fallback: "browser"
      },
      source: `${remoteHost}:${port}`,
      destination: `${localHost}:49152`,
      protocol: protocol === "ipv4" || protocol === "ipv6" ? "TCP" : protocol.toUpperCase(),
      info: "ACK"
    },
    {
      interfaceName,
      network: protocol === "ipv6" ? "ipv6" : "ipv4",
      app: {
        name: "curl",
        pid: 30418,
        fallback: "terminal"
      },
      source: `${localHost}:49154`,
      destination: `${host || "34.117.59.81"}:${port}`,
      protocol: protocol === "ipv4" || protocol === "ipv6" ? "TCP" : protocol.toUpperCase(),
      info: "SYN"
    }
  ];
}

function interfaceHost(interfaceName: string, protocol: Protocol): string {
  if (protocol === "ipv6") {
    return "[2a06:c701:4bf6:a500:e0da:bba6:2ba1:24b8]";
  }

  switch (interfaceName) {
    case "lo":
      return "127.0.0.1";
    case "tailscale0":
      return "100.74.136.46";
    case "docker0":
      return "172.17.0.1";
    default:
      return "10.0.0.8";
  }
}

function defaultRemoteHost(protocol: Protocol): string {
  if (protocol === "ipv6") {
    return "[2a06:4700:4700::1111]";
  }

  if (protocol === "icmp" || protocol === "arp") {
    return "10.0.0.1";
  }

  return "142.250.75.142";
}

function defaultPort(protocol: Protocol): string {
  return protocol === "udp" ? "53" : "443";
}
