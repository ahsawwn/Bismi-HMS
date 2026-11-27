import type { Role } from "../schemas/authSchema";

const BILLING_ROLES: readonly Role[] = ["admin", "reception", "accountant"];
const DESK_ROLES: readonly Role[] = ["admin", "reception"];

/** Billing totals, invoices and charges are visible only to desk/finance roles. */
export function canViewBilling(role: Role | undefined): boolean {
  return role !== undefined && BILLING_ROLES.includes(role);
}

/** Combined packets include an invoice, so only the front desk may print them. */
export function canPrintPackets(role: Role | undefined): boolean {
  return role !== undefined && DESK_ROLES.includes(role);
}

/** Doctors may follow an indoor stay, but only the front desk changes beds. */
export function canManageIpd(role: Role | undefined): boolean {
  return role !== undefined && DESK_ROLES.includes(role);
}
