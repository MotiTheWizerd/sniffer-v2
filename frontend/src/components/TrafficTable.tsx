import { AppWindow } from "lucide-react";

import type { AppIdentity, PacketRow } from "../types";

type TrafficTableProps = {
  packets: PacketRow[];
  isRunning: boolean;
};

export function TrafficTable({ packets, isRunning }: TrafficTableProps) {
  return (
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
      {packets.length === 0 ? <div className="empty-row">No packets match the current filters.</div> : null}
      {packets.map((packet) => (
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
