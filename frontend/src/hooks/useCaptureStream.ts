import React from "react";

import { parsePositiveInt } from "../lib/utils";
import { makePreviewPacket } from "../mocks/previewPackets";
import type { CaptureFilters, PacketRow } from "../types";

const BUFFER_LIMIT = 120;
const TICK_MS = 750;

type UseCaptureStreamOptions = {
  isRunning: boolean;
  filters: CaptureFilters;
  countInput: string;
  initialPackets: PacketRow[];
  onComplete: () => void;
};

export function useCaptureStream({
  isRunning,
  filters,
  countInput,
  initialPackets,
  onComplete
}: UseCaptureStreamOptions): PacketRow[] {
  const [packets, setPackets] = React.useState<PacketRow[]>(initialPackets);
  const nextPacketId = React.useRef(initialPackets.length + 1);
  const wasRunning = React.useRef(false);
  const onCompleteRef = React.useRef(onComplete);
  onCompleteRef.current = onComplete;

  React.useEffect(() => {
    if (isRunning && !wasRunning.current) {
      setPackets([]);
      nextPacketId.current = 1;
    }
    wasRunning.current = isRunning;
  }, [isRunning]);

  const { selectedInterface, protocol, port, host } = filters;

  React.useEffect(() => {
    if (!isRunning) {
      return undefined;
    }

    const timer = window.setInterval(() => {
      setPackets((current) => {
        const maxPackets = parsePositiveInt(countInput);
        if (maxPackets && current.length >= maxPackets) {
          onCompleteRef.current();
          return current;
        }

        // Mock source. Swap this line for the real backend packet event when SSE/Tauri lands.
        const packet = makePreviewPacket(nextPacketId.current, {
          selectedInterface,
          protocol,
          port,
          host
        });
        nextPacketId.current += 1;

        return [packet, ...current].slice(0, BUFFER_LIMIT);
      });
    }, TICK_MS);

    return () => window.clearInterval(timer);
  }, [countInput, host, isRunning, port, protocol, selectedInterface]);

  return packets;
}
