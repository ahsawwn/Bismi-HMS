import { ApiError, apiCall } from "@/shared/lib/api";
import { shiftSchema, type Shift } from "../schemas/shiftSchema";
import {
  closeOrphanedShiftSchema,
  shiftAlreadyOpenSchema,
  type CloseOrphanedShiftInput,
  type ShiftAlreadyOpen,
} from "../schemas/shiftRecoverySchema";

/** A new session in the caller's paused or orphaned shift. */
export function resumeOrphanedShift(shiftId: number): Promise<Shift> {
  return apiCall("POST", "/resume_orphaned_shift", { shiftId }, shiftSchema);
}

export function closeOrphanedShift(input: CloseOrphanedShiftInput): Promise<Shift> {
  return apiCall(
    "POST",
    "/close_orphaned_shift",
    { input: closeOrphanedShiftSchema.parse(input) },
    shiftSchema,
  );
}

/** The existing shift named by a SHIFT_ALREADY_OPEN refusal, if that is what this is. */
export function alreadyOpenShift(error: unknown): ShiftAlreadyOpen | null {
  if (!(error instanceof ApiError) || error.code !== "SHIFT_ALREADY_OPEN") return null;
  const parsed = shiftAlreadyOpenSchema.safeParse(error.data);
  return parsed.success ? parsed.data : null;
}
