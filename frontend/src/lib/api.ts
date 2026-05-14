export type InterfaceDto = {
  name: string;
  mac: string | null;
  addresses: string[];
  flags: number;
};

export async function fetchInterfaces(): Promise<InterfaceDto[]> {
  const response = await fetch("/api/interfaces");
  if (!response.ok) {
    throw new Error(`GET /api/interfaces failed: ${response.status} ${response.statusText}`);
  }
  return response.json();
}
