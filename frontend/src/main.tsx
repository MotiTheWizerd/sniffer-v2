import React from "react";
import ReactDOM from "react-dom/client";
import {
  Activity,
  AppWindow,
  Copy,
  EthernetPort,
  Filter,
  Hexagon,
  Play,
  ShieldCheck,
  Square,
  Terminal,
  Wifi
} from "lucide-react";
import "./styles.css";

type Protocol = "tcp" | "udp" | "icmp" | "arp" | "ipv4" | "ipv6";

type InterfaceInfo = {
  name: string;
  address: string;
  kind: "wifi" | "wired" | "loopback" | "vpn" | "docker";
  active: boolean;
};

type PacketRow = {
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

type AppIdentity = {
  name: string;
  pid?: number;
  icon?: string;
  fallback: "browser" | "terminal" | "system" | "unknown";
};

const interfaces: InterfaceInfo[] = [
  {
    name: "wlp2s0",
    address: "10.0.0.8/24",
    kind: "wifi",
    active: true
  },
  {
    name: "lo",
    address: "127.0.0.1/8",
    kind: "loopback",
    active: true
  },
  {
    name: "tailscale0",
    address: "100.74.136.46/32",
    kind: "vpn",
    active: true
  },
  {
    name: "enp1s0",
    address: "No address",
    kind: "wired",
    active: false
  },
  {
    name: "docker0",
    address: "172.17.0.1/16",
    kind: "docker",
    active: false
  }
];

const protocolOptions: Protocol[] = ["tcp", "udp", "icmp", "arp", "ipv4", "ipv6"];

function App() {
  const [selectedInterface, setSelectedInterface] = React.useState("wlp2s0");
  const [protocol, setProtocol] = React.useState<Protocol>("tcp");
  const [port, setPort] = React.useState("443");
  const [host, setHost] = React.useState("");
  const [count, setCount] = React.useState("100");
  const [hex, setHex] = React.useState(false);
  const [copied, setCopied] = React.useState(false);
  const [isRunning, setIsRunning] = React.useState(false);
  const [packets, setPackets] = React.useState<PacketRow[]>(samplePackets);
  const nextPacketId = React.useRef(samplePackets.length + 1);

  const command = buildCommand({
    selectedInterface,
    protocol,
    port,
    host,
    count,
    hex
  });
  const visiblePackets = React.useMemo(
    () =>
      packets
        .filter((packet) =>
          packetMatches(packet, {
            selectedInterface,
            protocol,
            port,
            host
          })
        )
        .slice(0, parsePositiveInt(count) ?? packets.length),
    [count, host, packets, port, protocol, selectedInterface]
  );

  async function copyCommand() {
    await navigator.clipboard.writeText(command);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1400);
  }

  function toggleCapture() {
    setIsRunning((current) => {
      if (current) {
        return false;
      }

      setPackets([]);
      nextPacketId.current = 1;
      return true;
    });
  }

  React.useEffect(() => {
    if (!isRunning) {
      return undefined;
    }

    const timer = window.setInterval(() => {
      setPackets((current) => {
        const maxPackets = parsePositiveInt(count);
        if (maxPackets && current.length >= maxPackets) {
          setIsRunning(false);
          return current;
        }

        const packet = makePreviewPacket(nextPacketId.current, {
          selectedInterface,
          protocol,
          port,
          host
        });
        nextPacketId.current += 1;

        return [packet, ...current].slice(0, 120);
      });
    }, 750);

    return () => window.clearInterval(timer);
  }, [count, host, isRunning, port, protocol, selectedInterface]);

  return (
    <main className="app-shell">
      <section className="workspace">
        <aside className="sidebar" aria-label="Interfaces">
          <div className="brand-row">
            <div className="brand-mark">
              <Activity size={20} />
            </div>
            <div>
              <h1>Sniffer</h1>
              <p>Local packet capture</p>
            </div>
          </div>

          <div className="section-label">Interfaces</div>
          <div className="interface-list">
            {interfaces.map((item) => (
              <button
                className={item.name === selectedInterface ? "interface active" : "interface"}
                key={item.name}
                onClick={() => setSelectedInterface(item.name)}
                type="button"
              >
                <InterfaceIcon kind={item.kind} />
                <span>
                  <strong>{item.name}</strong>
                  <small>{item.address}</small>
                </span>
                <i className={item.active ? "status on" : "status"} />
              </button>
            ))}
          </div>
        </aside>

        <section className="main-panel">
          <header className="topbar">
            <div>
              <span className="eyebrow">Capture profile</span>
              <h2>{selectedInterface}</h2>
            </div>
            <button className={isRunning ? "primary-button stop" : "primary-button"} onClick={toggleCapture} type="button">
              {isRunning ? <Square size={16} /> : <Play size={17} />}
              {isRunning ? "Stop" : "Start"}
            </button>
          </header>

          <section className="control-grid" aria-label="Capture controls">
            <div className="panel">
              <div className="panel-title">
                <Filter size={17} />
                Filters
              </div>

              <label className="field">
                <span>Protocol</span>
                <div className="segmented">
                  {protocolOptions.map((option) => (
                    <button
                      className={protocol === option ? "selected" : ""}
                      key={option}
                      onClick={() => setProtocol(option)}
                      type="button"
                    >
                      {option.toUpperCase()}
                    </button>
                  ))}
                </div>
              </label>

              <div className="field-row">
                <label className="field">
                  <span>Port</span>
                  <input
                    disabled={!supportsPorts(protocol)}
                    inputMode="numeric"
                    onChange={(event) => setPort(event.target.value)}
                    placeholder={supportsPorts(protocol) ? "any" : "not used"}
                    value={port}
                  />
                </label>
                <label className="field">
                  <span>Packet count</span>
                  <input
                    inputMode="numeric"
                    onChange={(event) => setCount(event.target.value)}
                    value={count}
                  />
                </label>
              </div>

              <label className="field">
                <span>Host</span>
                <input
                  onChange={(event) => setHost(event.target.value)}
                  placeholder="192.168.1.20 or empty"
                  value={host}
                />
              </label>

              <label className="toggle-row">
                <span>
                  <Hexagon size={16} />
                  Payload hex preview
                </span>
                <input checked={hex} onChange={(event) => setHex(event.target.checked)} type="checkbox" />
              </label>
            </div>

            <div className="panel">
              <div className="panel-title">
                <Terminal size={17} />
                Command
              </div>
              <pre className="command-box">{command}</pre>
              <div className="button-row">
                <button className="secondary-button" onClick={copyCommand} type="button">
                  <Copy size={16} />
                  {copied ? "Copied" : "Copy"}
                </button>
                <span className="hint">
                  <ShieldCheck size={15} />
                  Requires sudo or raw socket capabilities
                </span>
              </div>
            </div>
          </section>

          <section className="traffic-table" aria-label="Packet preview">
            <div className="capture-status">
              <span className={isRunning ? "capture-dot live" : "capture-dot"} />
              <strong>{isRunning ? "Preview capture running" : "Capture stopped"}</strong>
              <small>
                {isRunning
                  ? "The GUI is responding now; backend streaming is the next connection."
                  : "Press Start to test the capture flow in the UI."}
              </small>
            </div>
            <div className="table-header">
              <span>Time</span>
              <span>App</span>
              <span>Source</span>
              <span>Destination</span>
              <span>Protocol</span>
              <span>Info</span>
            </div>
            {visiblePackets.length === 0 ? (
              <div className="empty-row">
                No packets match the current filters.
              </div>
            ) : null}
            {visiblePackets.map((packet) => (
              <div className="table-row" key={packet.id}>
                <span>{packet.time}</span>
                <span>
                  <AppBadge app={packet.app} />
                </span>
                <span>{packet.source}</span>
                <span>{packet.destination}</span>
                <span>
                  <b>{packet.protocol}</b>
                </span>
                <span>{packet.info}</span>
              </div>
            ))}
          </section>
        </section>
      </section>
    </main>
  );
}

function AppBadge({ app }: { app: AppIdentity }) {
  return (
    <span className="app-badge" title={app.pid ? `${app.name} PID ${app.pid}` : app.name}>
      {app.icon ? (
        <img alt="" src={app.icon} />
      ) : (
        <span className={`app-fallback ${app.fallback}`}>
          <AppWindow size={15} />
        </span>
      )}
      <span className="app-copy">
        <strong>{app.name}</strong>
        <small>{app.pid ? `PID ${app.pid}` : "No process match"}</small>
      </span>
    </span>
  );
}

function makePreviewPacket(
  id: number,
  filters: {
    selectedInterface: string;
    protocol: Protocol;
    port: string;
    host: string;
  }
): PacketRow {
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

function packetMatches(
  packet: PacketRow,
  filters: {
    selectedInterface: string;
    protocol: Protocol;
    port: string;
    host: string;
  }
) {
  return (
    packet.interfaceName === filters.selectedInterface &&
    protocolMatches(packet, filters.protocol) &&
    portMatches(packet, filters.port) &&
    hostMatches(packet, filters.host)
  );
}

function protocolMatches(packet: PacketRow, protocol: Protocol) {
  if (protocol === "ipv4" || protocol === "ipv6") {
    return packet.network === protocol;
  }

  return packet.protocol.toLowerCase() === protocol;
}

function portMatches(packet: PacketRow, port: string) {
  if (packet.protocol !== "TCP" && packet.protocol !== "UDP") {
    return true;
  }

  const cleanPort = port.trim();
  if (!cleanPort) {
    return true;
  }

  return endpointPort(packet.source) === cleanPort || endpointPort(packet.destination) === cleanPort;
}

function hostMatches(packet: PacketRow, host: string) {
  const cleanHost = normalizeHost(host);
  if (!cleanHost) {
    return true;
  }

  return normalizeHost(endpointHost(packet.source)) === cleanHost || normalizeHost(endpointHost(packet.destination)) === cleanHost;
}

function endpointHost(endpoint: string) {
  if (endpoint.startsWith("[") && endpoint.includes("]")) {
    return endpoint.slice(1, endpoint.indexOf("]"));
  }

  const lastColon = endpoint.lastIndexOf(":");
  if (lastColon === -1 || endpoint.indexOf(":") !== lastColon) {
    return endpoint;
  }

  return endpoint.slice(0, lastColon);
}

function endpointPort(endpoint: string) {
  const lastColon = endpoint.lastIndexOf(":");
  if (lastColon === -1) {
    return "";
  }

  return endpoint.slice(lastColon + 1);
}

function parsePositiveInt(value: string) {
  const parsed = Number.parseInt(value, 10);
  return Number.isFinite(parsed) && parsed > 0 ? parsed : undefined;
}

function normalizeHost(host: string) {
  return host.trim().replace(/^\[/, "").replace(/\]$/, "");
}

function interfaceHost(interfaceName: string, protocol: Protocol) {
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

function defaultRemoteHost(protocol: Protocol) {
  if (protocol === "ipv6") {
    return "[2a06:4700:4700::1111]";
  }

  if (protocol === "icmp" || protocol === "arp") {
    return "10.0.0.1";
  }

  return "142.250.75.142";
}

function defaultPort(protocol: Protocol) {
  return protocol === "udp" ? "53" : "443";
}

function supportsPorts(protocol: Protocol) {
  return protocol === "tcp" || protocol === "udp" || protocol === "ipv4" || protocol === "ipv6";
}

function InterfaceIcon({ kind }: { kind: InterfaceInfo["kind"] }) {
  if (kind === "wifi") {
    return <Wifi size={18} />;
  }

  return <EthernetPort size={18} />;
}

function buildCommand({
  selectedInterface,
  protocol,
  port,
  host,
  count,
  hex
}: {
  selectedInterface: string;
  protocol: Protocol;
  port: string;
  host: string;
  count: string;
  hex: boolean;
}) {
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

const samplePackets: PacketRow[] = [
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

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
