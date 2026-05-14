import { Filter, Hexagon } from "lucide-react";

import { supportsPorts } from "../lib/packetFilter";
import { protocolOptions, type Protocol } from "../types";

type FiltersPanelProps = {
  protocol: Protocol;
  port: string;
  host: string;
  count: string;
  hex: boolean;
  onProtocolChange: (protocol: Protocol) => void;
  onPortChange: (port: string) => void;
  onHostChange: (host: string) => void;
  onCountChange: (count: string) => void;
  onHexChange: (hex: boolean) => void;
};

export function FiltersPanel({
  protocol,
  port,
  host,
  count,
  hex,
  onProtocolChange,
  onPortChange,
  onHostChange,
  onCountChange,
  onHexChange
}: FiltersPanelProps) {
  return (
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
              onClick={() => onProtocolChange(option)}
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
            onChange={(event) => onPortChange(event.target.value)}
            placeholder={supportsPorts(protocol) ? "any" : "not used"}
            value={port}
          />
        </label>
        <label className="field">
          <span>Packet count</span>
          <input
            inputMode="numeric"
            onChange={(event) => onCountChange(event.target.value)}
            value={count}
          />
        </label>
      </div>

      <label className="field">
        <span>Host</span>
        <input
          onChange={(event) => onHostChange(event.target.value)}
          placeholder="192.168.1.20 or empty"
          value={host}
        />
      </label>

      <label className="toggle-row">
        <span>
          <Hexagon size={16} />
          Payload hex preview
        </span>
        <input checked={hex} onChange={(event) => onHexChange(event.target.checked)} type="checkbox" />
      </label>
    </div>
  );
}
