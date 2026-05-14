import { Play, Square } from "lucide-react";

type TopbarProps = {
  selectedInterface: string;
  isRunning: boolean;
  onToggle: () => void;
};

export function Topbar({ selectedInterface, isRunning, onToggle }: TopbarProps) {
  return (
    <header className="topbar">
      <div>
        <span className="eyebrow">Capture profile</span>
        <h2>{selectedInterface}</h2>
      </div>
      <button
        className={isRunning ? "primary-button stop" : "primary-button"}
        onClick={onToggle}
        type="button"
      >
        {isRunning ? <Square size={16} /> : <Play size={17} />}
        {isRunning ? "Stop" : "Start"}
      </button>
    </header>
  );
}
