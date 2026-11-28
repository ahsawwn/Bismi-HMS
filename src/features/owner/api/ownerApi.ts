import { apiCall } from "@/shared/lib/api";
import { ownerOpsSchema, type OwnerOps } from "../schemas/ownerSchema";

export function getOwnerOps(): Promise<OwnerOps> {
  return apiCall("GET", "/get_owner_ops", undefined, ownerOpsSchema);
}
