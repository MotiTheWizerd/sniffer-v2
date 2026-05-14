import React from "react";

import { CommandPanel } from "./components/CommandPanel";
import { FiltersPanel } from "./components/FiltersPanel";
import { Sidebar } from "./components/Sidebar";
import { Topbar } from "./components/Topbar";
import { TrafficTable } from "./components/TrafficTable";
import { useCaptureStream } from "./hooks/useCaptureStream";
import { useInterfaces } from "./hooks/useInterfaces";
import { buildCommand } from "./lib/buildCommand";
import { packetMatches } from "./lib/packetFilter";
import { parsePositiveInt } from "./lib/utils";
import { samplePackets } from "./mocks/samplePackets";
import type { CaptureFilters, Protocol } from "./types";

export function App() {
  const { interfaces, loading: interfacesLoading, error: interfacesError } = useInterfaces();

  const [selectedInterface, setSelectedInterface] = React.useState("");
  const [protocol, setProtocol] = React.useState<Protocol>("tcp");
  const [port, setPort] = React.useState("443");
  const [host, setHost] = React.useState("");
  const [count, setCount] = React.useState("100");
  const [hex, setHex] = React.useState(false);
  const [isRunning, setIsRunning] = React.useState(false);

  React.useEffect(() => {
    if (interfaces.length === 0) return;
    if (!interfaces.some((iface) => iface.name === selectedInterface)) {
      setSelectedInterface(interfaces[0].name);
    }
  }, [interfaces, selectedInterface]);

  const filters: CaptureFilters = React.useMemo(
    () => ({ selectedInterface, protocol, port, host }),
    [selectedInterface, protocol, port, host]
  );

  const command = buildCommand({ selectedInterface, protocol, port, host, count, hex });

  const packets = useCaptureStream({
    isRunning,
    filters,
    countInput: count,
    initialPackets: samplePackets,
    onComplete: () => setIsRunning(false)
  });

  const visiblePackets = React.useMemo(
    () =>
      packets
        .filter((packet) => packetMatches(packet, filters))
        .slice(0, parsePositiveInt(count) ?? packets.length),
    [count, filters, packets]
  );

  function toggleCapture() {
    setIsRunning((current) => !current);
  }

  return (
    <main className="app-shell">
      <section className="workspace">
        <Sidebar
          interfaces={interfaces}
          selectedInterface={selectedInterface}
          onSelect={setSelectedInterface}
          loading={interfacesLoading}
          error={interfacesError}
        />

        <section className="main-panel">
          <Topbar selectedInterface={selectedInterface} isRunning={isRunning} onToggle={toggleCapture} />

          <section className="control-grid" aria-label="Capture controls">
            <FiltersPanel
              protocol={protocol}
              port={port}
              host={host}
              count={count}
              hex={hex}
              onProtocolChange={setProtocol}
              onPortChange={setPort}
              onHostChange={setHost}
              onCountChange={setCount}
              onHexChange={setHex}
            />
            <CommandPanel command={command} />
          </section>

          <TrafficTable packets={visiblePackets} isRunning={isRunning} />
        </section>
      </section>
    </main>
  );
}
