import { Activity, EthernetPort, Wifi } from "lucide-react";

import type { InterfaceInfo } from "../types";

type SidebarProps = {
  interfaces: InterfaceInfo[];
  selectedInterface: string;
  onSelect: (name: string) => void;
  loading: boolean;
  error: Error | null;
};

export function Sidebar({ interfaces, selectedInterface, onSelect, loading, error }: SidebarProps) {
  return (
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
        {loading ? <div className="interface-status">Loading interfaces…</div> : null}
        {error ? <div className="interface-status error">{error.message}</div> : null}
        {!loading && !error && interfaces.length === 0 ? (
          <div className="interface-status">No interfaces reported.</div>
        ) : null}
        {interfaces.map((item) => (
          <button
            className={item.name === selectedInterface ? "interface active" : "interface"}
            key={item.name}
            onClick={() => onSelect(item.name)}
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
  );
}

function InterfaceIcon({ kind }: { kind: InterfaceInfo["kind"] }) {
  if (kind === "wifi") {
    return <Wifi size={18} />;
  }

  return <EthernetPort size={18} />;
}
