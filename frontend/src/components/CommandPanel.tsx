import React from "react";
import { Copy, ShieldCheck, Terminal } from "lucide-react";

type CommandPanelProps = {
  command: string;
};

export function CommandPanel({ command }: CommandPanelProps) {
  const [copied, setCopied] = React.useState(false);

  async function copyCommand() {
    await navigator.clipboard.writeText(command);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1400);
  }

  return (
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
  );
}
