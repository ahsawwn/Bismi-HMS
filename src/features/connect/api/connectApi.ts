import { ApiError, deviceCommand } from "@/shared/lib/api";
import { httpProbe } from "@/shared/lib/http";
import { getServerUrl, setServerUrl } from "@/shared/lib/serverConfig";
import { writeToken } from "@/shared/lib/session";
import { localIpSchema, serverProbeSchema, serverUrlFromInput } from "../schemas/connectSchema";

export { getServerUrl };

/**
 * Checks that an address answers like a Bismi server. Uses the public auth
 * status route, which every server version has and which needs no token.
 */
export async function testServer(address: string): Promise<string> {
  const url = serverUrlFromInput(address);
  if (!url) throw new ApiError("INVALID_ADDRESS", "Use an address such as 192.168.1.10:3777");
  const result = await httpProbe(url, "/auth/status");
  if (!result.ok) {
    const message =
      result.error.code === "NETWORK_ERROR"
        ? `Server unreachable at ${url}. Check the address and that this device is on the hospital Wi-Fi.`
        : result.error.message;
    throw new ApiError(result.error.code, message);
  }
  const parsed = serverProbeSchema.safeParse(result.data);
  if (!parsed.success) {
    throw new ApiError("NOT_A_BISMI_SERVER", `${url} answered, but it is not the hospital server.`);
  }
  return url;
}

/** Tests first, so a typo never gets saved as the server address. */
export async function saveServer(address: string): Promise<string> {
  const url = await testServer(address);
  const previous = await getServerUrl();
  // A bearer token belongs to one server; never send it to a different one.
  if (previous !== url) await writeToken(null);
  await setServerUrl(url);
  return url;
}

/** This phone's own LAN address (null in a browser or when not on Wi-Fi). */
export async function getLocalIp(): Promise<string | null> {
  return (await deviceCommand("get_local_ip", localIpSchema)) ?? null;
}
