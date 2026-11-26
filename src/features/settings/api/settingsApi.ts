import { z } from "zod";

import { invokeCommand } from "@/shared/lib/tauri";
import {
  auditLogSchema,
  restoreResultSchema,
  settingsMapSchema,
  type AuditLog,
  type RestoreResult,
  type SettingsMap,
} from "../schemas/settingsSchema";

async function call<T>(
  command: string,
  args: Record<string, unknown>,
  schema: z.ZodType<T>
): Promise<T> {
  const result = await invokeCommand<unknown>(command, args);
  if (!result.ok) throw new Error(result.error.message);
  return schema.parse(result.data);
}

export function listSettings(): Promise<SettingsMap> {
  return call("list_settings", {}, settingsMapSchema);
}

export function updateSetting(key: string, value: string): Promise<void> {
  return call("set_setting", { key, value }, z.unknown().transform(() => undefined));
}

export function listAuditLog(): Promise<AuditLog[]> {
  return call("list_audit_log", {}, z.array(auditLogSchema));
}

export function backupDatabase(destination: string): Promise<string> {
  return call("backup_database", { destination }, z.string());
}

export function restoreDatabase(source: string): Promise<RestoreResult> {
  return call("restore_database", { source }, restoreResultSchema);
}
