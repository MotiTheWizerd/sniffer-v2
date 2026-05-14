import React from "react";

import { startCapture, stopCapture, type StreamEvent } from "../lib/api";
import { streamPacketToRow } from "../lib/streamRow";
import { parsePositiveInt } from "../lib/utils";
import type { CaptureFilters, PacketRow } from "../types";

const BUFFER_LIMIT = 120;

type UseCaptureStreamOptions = {
  isRunning: boolean;
  filters: CaptureFilters;
  countInput: string;
  onComplete: () => void;
};

type UseCaptureStreamResult = {
  packets: PacketRow[];
  error: string | null;
};

export function useCaptureStream({
  isRunning,
  filters,
  countInput,
  onComplete,
}: UseCaptureStreamOptions): UseCaptureStreamResult {
  const [packets, setPackets] = React.useState<PacketRow[]>([]);
  const [error, setError] = React.useState<string | null>(null);
  const nextId = React.useRef(1);

  const onCompleteRef = React.useRef(onComplete);
  onCompleteRef.current = onComplete;
  const filtersRef = React.useRef(filters);
  filtersRef.current = filters;
  const isRunningRef = React.useRef(isRunning);
  isRunningRef.current = isRunning;

  React.useEffect(() => {
    const source = new EventSource("/api/capture/stream");

    source.onmessage = (message) => {
      let event: StreamEvent;
      try {
        event = JSON.parse(message.data) as StreamEvent;
      } catch {
        return;
      }
      handleEvent(event, setPackets, nextId, setError);
    };

    source.onerror = () => {
      // EventSource auto-reconnects; no need to mark a hard error.
    };

    return () => source.close();
  }, []);

  React.useEffect(() => {
    if (!isRunning) return;

    let cancelled = false;
    setError(null);

    startCapture(filtersRef.current).catch((err: Error) => {
      if (cancelled) return;
      setError(err.message);
      onCompleteRef.current();
    });

    return () => {
      cancelled = true;
      void stopCapture();
    };
  }, [isRunning]);

  React.useEffect(() => {
    if (!isRunning) return;
    const max = parsePositiveInt(countInput);
    if (max && packets.length >= max) {
      onCompleteRef.current();
    }
  }, [packets.length, countInput, isRunning]);

  return { packets, error };
}

function handleEvent(
  event: StreamEvent,
  setPackets: React.Dispatch<React.SetStateAction<PacketRow[]>>,
  nextId: React.RefObject<number>,
  setError: React.Dispatch<React.SetStateAction<string | null>>,
) {
  switch (event.kind) {
    case "started":
      nextId.current = 1;
      setPackets([]);
      setError(null);
      break;
    case "packet": {
      const row = streamPacketToRow(event, nextId.current);
      nextId.current += 1;
      setPackets((prev) => [row, ...prev].slice(0, BUFFER_LIMIT));
      break;
    }
    case "stopped":
      break;
    case "error":
      setError(event.message);
      break;
  }
}
