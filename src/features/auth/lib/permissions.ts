import type { Capability, SessionUser } from "../schemas/authSchema";

/** UI-only capabilities; the server re-checks them on every command. */
export function hasCapability(
  user: SessionUser | null | undefined,
  capability: Capability,
): boolean {
  return user?.permissions.includes(capability) ?? false;
}

/** Billing totals, invoices and charges are visible only to finance roles. */
export function canViewBilling(user: SessionUser | null | undefined): boolean {
  return hasCapability(user, "finance");
}

/** Money is taken, returned and voided at the front desk. */
export function canCollect(user: SessionUser | null | undefined): boolean {
  return hasCapability(user, "desk");
}

/** Combined packets include an invoice, so only the front desk may print them. */
export function canPrintPackets(user: SessionUser | null | undefined): boolean {
  return hasCapability(user, "desk");
}

/** Doctors may follow an indoor stay, but only the front desk changes beds. */
export function canManageIpd(user: SessionUser | null | undefined): boolean {
  return hasCapability(user, "desk");
}

/** Destructive corrections are reserved for the administrator. */
export function canDelete(user: SessionUser | null | undefined): boolean {
  return hasCapability(user, "admin");
}
