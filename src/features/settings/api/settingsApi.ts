import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  auditFilterSchema,
  auditLogSchema,
  restoreResultSchema,
  settingsMapSchema,
  type AuditFilter,
  type AuditLog,
  type RestoreResult,
  type SettingsMap,
} from "../schemas/settingsSchema";

const voidSchema = z.unknown().transform((): void => undefined);

export function listSettings(): Promise<SettingsMap> {
  return apiCall("GET", "/list_settings", undefined, settingsMapSchema);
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
