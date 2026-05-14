import { AppWindow } from "lucide-react";

import type { AppIdentity, PacketRow } from "../types";

type TrafficTableProps = {
  packets: PacketRow[];
  isRunning: boolean;
  error: string | null;
};

export function TrafficTable({ packets, isRunning, error }: TrafficTableProps) {
  return (
    <section className="traffic-table" aria-label="Packet preview">
      <div className="capture-status">
        <span className={isRunning ? "capture-dot live" : "capture-dot"} />
        <strong>{statusTitle(isRunning, error)}</strong>
        <small>{statusSubtitle(isRunning, error)}</small>
      </div>
      <div className="table-header">
        <span>Time</span>
        <span>App</span>
        <span>Source</span>
        <span>Destination</span>
        <span>Protocol</span>
        <span>Info</span>
      </div>
      {packets.length === 0 ? <div className="empty-row">No packets yet.</div> : null}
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

function statusTitle(isRunning: boolean, error: string | null): string {
  if (error) return "Capture error";
  if (isRunning) return "Capture running";
  return "Capture stopped";
}

function statusSubtitle(isRunning: boolean, error: string | null): string {
  if (error) return error;
  if (isRunning) return "Receiving packets from the Rust backend.";
  return "Press Start to begin a live capture.";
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
