import { z } from "zod";

export const DEFAULT_SERVER_PORT = 3777;

/**
 * Staff type "192.168.1.10" or "192.168.1.10:3777"; a scheme and the default
 * port are added. Anything that is not a plain http(s) origin is rejected.
 */
export function serverUrlFromInput(input: string): string | null {
  const trimmed = input.trim().replace(/\/+$/, "");
  if (!trimmed) return null;
  const withScheme = /^https?:\/\//i.test(trimmed) ? trimmed : `http://${trimmed}`;
  try {
    const url = new URL(withScheme);
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    if (!url.hostname || (url.pathname !== "/" && url.pathname !== "")) return null;
    if (!url.port && url.protocol === "http:") url.port = String(DEFAULT_SERVER_PORT);
    return `${url.protocol}//${url.host}`;
  } catch {
    return null;
  }
}

export const connectFormSchema = z.object({
  address: z
    .string()
    .trim()
    .min(1, "Enter the server address")
    .refine((value) => serverUrlFromInput(value) !== null, {
      message: "Use an address such as 192.168.1.10:3777",
    }),
});

export type ConnectFormInput = z.infer<typeof connectFormSchema>;

/**
 * What a Bismi server answers on `GET /api/auth/status` without a token:
 * exactly `{"ok":true}`, nothing that identifies the host or its data.
 */
export const serverProbeSchema = z.object({ ok: z.literal(true) }).strict();

/** `get_local_ip`: this device's private IPv4 address, or null. */
export const localIpSchema = z.ipv4().nullable();

/** "192.168.1.23" → "192.168.1." so staff only type the server's last number. */
export function subnetPrefix(ip: string): string {
  return ip.slice(0, ip.lastIndexOf(".") + 1);
}
