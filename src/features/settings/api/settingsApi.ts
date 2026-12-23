import { z } from "zod";

import { serverProbeSchema } from "@/features/connect/schemas/connectSchema";
import { apiCall } from "@/shared/lib/api";
import { httpProbe } from "@/shared/lib/http";
import {
  auditFilterSchema,
  auditLogSchema,
  lanInfoSchema,
  printerListResultSchema,
  testPrintResultSchema,
  type LanInfo,
  printPreferencesSchema,
  restoreResultSchema,
  settingsMapSchema,
  type AuditFilter,
  type AuditLog,
  type PrinterListResult,
  type PrintPreferences,
  type RestoreResult,
  type SettingsMap,
  type TestPrintResult,
} from "../schemas/settingsSchema";

const voidSchema = z.unknown().transform((): void => undefined);

export function listSettings(): Promise<SettingsMap> {
  return apiCall("GET", "/list_settings", undefined, settingsMapSchema);
}

export function getPrintPreferences(): Promise<PrintPreferences> {
  return apiCall("GET", "/get_print_preferences", undefined, printPreferencesSchema);
}

export function updateSetting(key: string, value: string): Promise<void> {
  return apiCall("POST", "/set_setting", { key, value }, voidSchema);
}

export function listAuditLog(): Promise<AuditLog[]> {
  return apiCall("GET", "/list_audit_log", undefined, z.array(auditLogSchema));
}

export function searchAuditLog(filter: AuditFilter): Promise<AuditLog[]> {
  const input = auditFilterSchema.parse(filter);
  return apiCall("POST", "/search_audit_log", { input }, z.array(auditLogSchema));
}

export function backupDatabase(destination: string): Promise<string> {
  return apiCall("POST", "/backup_database", { destination }, z.string());
}

export function restoreDatabase(source: string): Promise<RestoreResult> {
  return apiCall("POST", "/restore_database", { source }, restoreResultSchema);
}

export function getLanInfo(): Promise<LanInfo> {
  return apiCall("GET", "/get_lan_info", undefined, lanInfoSchema);
}

/** Windows' (or CUPS') own printer list, live status, and whether the saved
 * thermal/desk names are among them. Desktop-host only, like every other
 * physical print command. */
export function listPrinters(): Promise<PrinterListResult> {
  return apiCall("GET", "/list_printers", undefined, printerListResultSchema);
}

export function openWindowsPrinterSettings(): Promise<void> {
  return apiCall("POST", "/open_windows_printer_settings", undefined, voidSchema);
}

export function testPrint(target: "thermal" | "desk"): Promise<TestPrintResult> {
  return apiCall("POST", "/test_print", { target }, testPrintResultSchema);
}

export interface LanProbeResult {
  url: string;
  ok: boolean;
  detail: string;
}

/**
 * Hits the public `/api/auth/status` probe at the address phones use. Tries
 * plain HTTP, then HTTPS (the server switches to TLS when certificates exist).
 */
export async function probeLanServer(host: string, port: number): Promise<LanProbeResult> {
  let last: LanProbeResult | null = null;
  for (const scheme of ["http", "https"]) {
    const url = `${scheme}://${host}:${port}`;
    const result = await httpProbe(url, "/auth/status");
    if (result.ok) {
      const parsed = serverProbeSchema.safeParse(result.data);
      return parsed.success
        ? { url, ok: true, detail: 'Answered {"ok":true}' }
        : { url, ok: false, detail: `Unexpected reply: ${JSON.stringify(result.data)}` };
    }
    last = { url, ok: false, detail: `${result.error.code}: ${result.error.message}` };
    if (result.error.code !== "NETWORK_ERROR") return last;
  }
  return last ?? { url: host, ok: false, detail: "No response" };
}
