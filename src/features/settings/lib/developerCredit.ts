/**
 * Live preview of the developer credit. Mirrors `branding_service::format_credit`
 * (Rust), which decides what is actually printed — change both together.
 */
export const CREDIT_DEFAULTS = {
  enabled: true,
  username: "ahsawwn",
  website: "ahsawwn.com",
  format: "{username} · {website}",
};

export type CreditValues = typeof CREDIT_DEFAULTS;

const EDGE = /^[\s·|\-–—,/]+|[\s·|\-–—,/]+$/g;

export function formatCredit({ enabled, username, website, format }: CreditValues): string | null {
  const user = username.trim();
  const site = website.trim();
  if (!enabled || (!user && !site)) return null;
  const pattern = format.trim() || CREDIT_DEFAULTS.format;
  const text = pattern
    .split("{username}").join(user)
    .split("{website}").join(site)
    .replace(EDGE, "")
    .replace(/\s+/g, " ");
  return text || null;
}
