import type { Capability, Role, SessionUser } from "../schemas/authSchema";

export const ALL_ROLES: readonly Role[] = [
  "admin",
  "reception",
  "doctor",
  "lab",
  "pharmacy",
  "accountant",
];
export const ADMIN_ONLY: readonly Role[] = ["admin"];
export const DESK_ROLES: readonly Role[] = ["admin", "reception"];
export const CONSULT_ROLES: readonly Role[] = ["admin", "doctor"];
export const FINANCE_ROLES: readonly Role[] = ["admin", "reception", "accountant"];
export const CLINICAL_READ_ROLES: readonly Role[] = ["admin", "reception", "doctor"];
export const PRESCRIBER_ROLES: readonly Role[] = ["admin", "reception", "doctor"];
export const LAB_READ_ROLES: readonly Role[] = ["admin", "reception", "doctor", "lab"];
export const LAB_ROLES: readonly Role[] = ["admin", "lab"];
export const PHARMACY_ROLES: readonly Role[] = ["admin", "pharmacy"];
/** Emergency trolley: backend TROLLEY_ROLES (pharmacy or desk capability). */
export const TROLLEY_ROLES: readonly Role[] = ["admin", "reception", "pharmacy"];
/** Night pharmacy: backend NIGHT_PHARMACY_ROLES (pharmacy or desk capability). */
export const NIGHT_PHARMACY_ROLES: readonly Role[] = ["admin", "reception", "pharmacy"];
/** Blood bank page: backend BLOODBANK_ROLES (lab or desk capability). */
export const BLOODBANK_ROLES: readonly Role[] = ["admin", "reception", "lab"];
/** Sample tubes and external dispatch: backend VIAL_ROLES (lab or desk capability). */
export const VIAL_ROLES: readonly Role[] = ["admin", "reception", "lab"];
/** Surgery / OT pages: backend OT_READ_ROLES (clinical read; nurses use the phone). */
export const OT_ROLES: readonly Role[] = ["admin", "reception", "doctor"];
/** Roles that work in their own shifts: backend SHIFT_ROLES (desk, pharmacy, finance). */
export const SHIFT_ROLES: readonly Role[] = ["admin", "reception", "pharmacy", "accountant"];
/** Tasks page: backend TASK_CREATE_ROLES (consult or desk); phones work tasks in the app. */
export const TASK_ROLES: readonly Role[] = ["admin", "reception", "doctor"];
export const QUEUE_ROLES: readonly Role[] = ["admin", "reception"];
export const DOCTOR_QUEUE_ROLES: readonly Role[] = ["admin", "doctor"];

const FINANCE_PATHS = [
  "/dashboard",
  "/invoices",
  "/payments",
  "/income",
  "/expenses",
  "/daily-records",
];
const CLINICAL_PATHS = ["/", "/visits", "/patients"];
const LAB_PATHS = ["/labs"];
/** Reception orders and bills lab tests here (create_lab_order + collect). */
const LAB_DESK_PATHS = ["/labs/order"];
const LAB_ADMIN_PATHS = [
  "/lab/print-approvals",
  "/labs/intake",
  "/labs/tests",
  "/labs/profiles",
];
/** `/attendance-qr` is the attendance station (fullscreen, outside MainLayout). */
const DESK_PATHS = ["/print-inbox", "/attendance", "/attendance-qr", "/roster"];
const IPD_PATHS = ["/ipd"];
const TROLLEY_PATHS = ["/pharmacy/trolley"];
const BLOODBANK_PATHS = ["/blood-bank"];
const VIAL_PATHS = ["/labs/dispatches"];
const OT_PATHS = ["/ot"];
const TASK_PATHS = ["/tasks"];
/** Chat: every signed-in role (membership is checked in chat_service). */
const CHAT_PATHS = ["/chat"];
const NIGHT_PHARMACY_PATHS = ["/pharmacy/night"];
const PHARMACY_PATHS = ["/pharmacy"];
const QUEUE_PATHS = ["/queue"];
const DOCTOR_QUEUE_PATHS = ["/doctor/queue"];
const ADMIN_PATHS = [
  "/owner",
  "/payroll",
  "/reports",
  "/earnings",
  "/shifts",
  "/settings",
  "/settings/doctors",
  "/settings/staff",
  "/settings/users",
];

/** Frontend spelling of the role matrix in docs/architecture.md. */
function matches(path: string, prefixes: readonly string[]): boolean {
  return prefixes.some((prefix) => path === prefix || (prefix !== "/" && path.startsWith(`${prefix}/`)));
}

export function rolesForPath(pathname: string): readonly Role[] {
  const path = pathname.replace(/\/+$/, "") || "/";
  if (matches(path, ADMIN_PATHS)) return ADMIN_ONLY;
  if (matches(path, FINANCE_PATHS)) return FINANCE_ROLES;
  // A patient's billing tab carries money: finance roles only.
  if (/^\/patients\/\d+\/billing$/.test(path)) return FINANCE_ROLES;
  if (matches(path, CLINICAL_PATHS)) return CLINICAL_READ_ROLES;
  if (matches(path, VIAL_PATHS)) return VIAL_ROLES;
  if (matches(path, LAB_DESK_PATHS)) return DESK_ROLES;
  if (matches(path, LAB_ADMIN_PATHS)) return LAB_ROLES;
  if (matches(path, LAB_PATHS)) return LAB_READ_ROLES;
  if (matches(path, DESK_PATHS)) return DESK_ROLES;
  if (matches(path, IPD_PATHS)) return CLINICAL_READ_ROLES;
  if (matches(path, TROLLEY_PATHS)) return TROLLEY_ROLES;
  if (matches(path, BLOODBANK_PATHS)) return BLOODBANK_ROLES;
  if (matches(path, OT_PATHS)) return OT_ROLES;
  if (matches(path, TASK_PATHS)) return TASK_ROLES;
  if (matches(path, CHAT_PATHS)) return ALL_ROLES;
  if (matches(path, NIGHT_PHARMACY_PATHS)) return NIGHT_PHARMACY_ROLES;
  if (matches(path, PHARMACY_PATHS)) return PHARMACY_ROLES;
  if (matches(path, QUEUE_PATHS)) return QUEUE_ROLES;
  if (matches(path, DOCTOR_QUEUE_PATHS)) return DOCTOR_QUEUE_ROLES;
  return ALL_ROLES;
}

export function canAccess(role: Role | undefined, allowed: readonly Role[]): boolean {
  return role !== undefined && allowed.includes(role);
}

/** Capability a route needs, mirroring the backend command groups. */
export function capabilityForPath(pathname: string): Capability | undefined {
  const path = pathname.replace(/\/+$/, "") || "/";
  if (matches(path, ADMIN_PATHS)) return "admin";
  if (matches(path, FINANCE_PATHS)) return "finance";
  if (matches(path, CLINICAL_PATHS) || matches(path, IPD_PATHS) || matches(path, OT_PATHS)) return "clinical_read";
  // Lab or desk capability; the backend checks per command.
  if (matches(path, VIAL_PATHS)) return undefined;
  if (matches(path, LAB_DESK_PATHS)) return "desk";
  if (matches(path, LAB_ADMIN_PATHS)) return "lab";
  if (matches(path, LAB_PATHS)) return "lab_read";
  if (matches(path, DESK_PATHS)) return "desk";
  // Pharmacy or desk capability; the backend checks which one per command.
  if (matches(path, NIGHT_PHARMACY_PATHS) || matches(path, BLOODBANK_PATHS)) return undefined;
  if (matches(path, PHARMACY_PATHS)) return "pharmacy";
  if (matches(path, QUEUE_PATHS) || matches(path, DOCTOR_QUEUE_PATHS)) return "queue";
  return undefined;
}

/** Route guard combining the fixed profile with live, editable permissions. */
export function canUserAccess(user: SessionUser | null | undefined, pathname: string): boolean {
  if (!canAccess(user?.role, rolesForPath(pathname))) return false;
  const capability = capabilityForPath(pathname);
  return capability === undefined || (user?.permissions.includes(capability) ?? false);
}

/** The page a role should see first after signing in. */
export function landingPathForRole(role: Role | undefined): string {
  switch (role) {
    case "doctor":
      return "/doctor/queue";
    case "lab":
      return "/labs";
    case "pharmacy":
      return "/pharmacy";
    case "accountant":
      return "/dashboard";
    case "reception":
      return "/queue";
    default:
      return "/";
  }
}

/** Keep a requested destination only when the role is allowed to open it. */
export function safeDestination(role: Role | undefined, requested?: string): string {
  const fallback = landingPathForRole(role);
  if (!requested || requested.startsWith("/login") || requested.startsWith("/setup")) {
    return fallback;
  }
  return canAccess(role, rolesForPath(requested)) ? requested : fallback;
}

export function roleLabel(role: Role): string {
  return role.charAt(0).toUpperCase() + role.slice(1);
}
