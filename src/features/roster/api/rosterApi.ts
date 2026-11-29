import { z } from "zod";

import { apiCall } from "@/shared/lib/api";
import {
  bulkResultSchema,
  rosterEntrySchema,
  staffRosterSchema,
  type BulkAssignInput,
  type RosterEntry,
  type SaveRosterInput,
  type StaffRoster,
} from "../schemas/rosterSchema";

export function listRoster(from: string, to: string): Promise<StaffRoster[]> {
  return apiCall("POST", "/list_roster", { from, to }, z.array(staffRosterSchema));
}

export function saveRosterEntry(input: SaveRosterInput): Promise<RosterEntry> {
  return apiCall("POST", "/save_roster_entry", { input }, rosterEntrySchema);
}

export function bulkAssignRoster(input: BulkAssignInput) {
  return apiCall("POST", "/bulk_assign_roster", { input }, bulkResultSchema);
}

export function deleteRosterEntry(id: number): Promise<boolean> {
  return apiCall("POST", "/delete_roster_entry", { id }, z.boolean());
}

export function getMyRoster(from: string, to: string): Promise<RosterEntry[]> {
  return apiCall("POST", "/get_my_roster", { from, to }, z.array(rosterEntrySchema));
}
