import React from "react";

import { fetchInterfaces, type InterfaceDto } from "../lib/api";
import type { InterfaceInfo } from "../types";

type UseInterfacesResult = {
  interfaces: InterfaceInfo[];
  loading: boolean;
  error: Error | null;
};

export function useInterfaces(): UseInterfacesResult {
  const [interfaces, setInterfaces] = React.useState<InterfaceInfo[]>([]);
  const [loading, setLoading] = React.useState(true);
  const [error, setError] = React.useState<Error | null>(null);

  React.useEffect(() => {
    let cancelled = false;

    fetchInterfaces()
      .then((dtos) => {
        if (cancelled) return;
        setInterfaces(dtos.map(toInterfaceInfo));
        setLoading(false);
      })
      .catch((err) => {
        if (cancelled) return;
        setError(err instanceof Error ? err : new Error(String(err)));
        setLoading(false);
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return { interfaces, loading, error };
}

function toInterfaceInfo(dto: InterfaceDto): InterfaceInfo {
  return {
    name: dto.name,
    address: pickAddress(dto.addresses),
    kind: classifyKind(dto.name),
    active: dto.addresses.length > 0
  };
}

function pickAddress(addresses: string[]): string {
  if (addresses.length === 0) {
    return "No address";
  }

  const ipv4 = addresses.find((address) => !address.includes(":"));
  return ipv4 ?? addresses[0];
}

function classifyKind(name: string): InterfaceInfo["kind"] {
  if (name === "lo") return "loopback";
  if (name.startsWith("docker") || name.startsWith("br-")) return "docker";
  if (name.startsWith("tailscale") || name.startsWith("wg") || name.startsWith("tun")) return "vpn";
  if (name.startsWith("wlp") || name.startsWith("wlan") || name.startsWith("wl")) return "wifi";
  return "wired";
}
