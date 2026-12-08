import type { Stream } from "@/types/config";

function streamScheme(stream: Stream): string {
  return stream.address.trim().toLowerCase();
}

function streamRank(stream: Stream): number {
  const address = streamScheme(stream);
  if (address.startsWith("rtmps://")) return 0;
  if (address.startsWith("srt://")) return 1;
  if (address.startsWith("rtmp://")) return 2;
  return 3;
}

export function streamSecurityLabel(stream: Stream): "TLS" | "SRT" | null {
  const address = streamScheme(stream);
  if (address.startsWith("rtmps://")) return "TLS";
  if (address.startsWith("srt://")) return "SRT";
  return null;
}

export function fullStreamUrl(stream: Stream): string {
  const address = stream.address.trim();
  const key = stream.key.trim().replace(/^[?&]/, "");
  if (!key) return address;
  if (/[?&]$/.test(address)) return `${address}${key}`;

  const separator = address.includes("?") ? "&" : "?";
  return `${address}${separator}${key}`;
}

export function sortStreamsBySecurity(streams: Stream[]): Stream[] {
  return [...streams].sort(
    (a, b) => streamRank(a) - streamRank(b) || a.type.localeCompare(b.type),
  );
}
