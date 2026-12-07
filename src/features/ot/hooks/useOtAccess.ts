import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import type { Surgery } from "../schemas/otSchema";

/** UI gating only; the server re-checks every command (and the surgery's team/ward scope). */
export function useOtAccess() {
  const { user } = useAuth();
  const consult = hasCapability(user, "consult");
  return {
    /** Book, edit, postpone, cancel, consumables: doctors and the desk. */
    canSchedule: consult || hasCapability(user, "desk"),
    /** Start, operative notes, complete, sign: doctors (admin too). */
    canOperate: consult,
    canChecklist: consult || hasCapability(user, "nursing"),
    canOverride: consult,
    /** Charges and prices. */
    canPrice: hasCapability(user, "desk"),
    seesMoney: hasCapability(user, "finance"),
    isAdmin: user?.role === "admin",
    /** Only the operating surgeon signs. */
    isSurgeonOf: (surgery: Surgery) => user?.role === "doctor" && user.doctorId === surgery.primarySurgeonId,
  };
}
