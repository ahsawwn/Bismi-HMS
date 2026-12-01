/** CNIC and phone spellings, the same rules as the server's `identifiers.rs`. */

const digitsOf = (value: string) => value.replace(/\D/g, "");

/** "3520212345671" → "35202-1234567-1", as far as it has been typed. */
export function formatCnic(value: string): string {
  const digits = digitsOf(value).slice(0, 13);
  return [digits.slice(0, 5), digits.slice(5, 12), digits.slice(12)].filter(Boolean).join("-");
}

/** "03001234567" or "+92 300 1234567" → "0300-1234567", as far as typed. */
export function formatMobile(value: string): string {
  let digits = digitsOf(value);
  if (digits.startsWith("0092")) digits = `0${digits.slice(4)}`;
  else if (digits.startsWith("92")) digits = `0${digits.slice(2)}`;
  digits = digits.slice(0, 11);
  return digits.length > 4 ? `${digits.slice(0, 4)}-${digits.slice(4)}` : digits;
}

export const isCnic = (value: string) => /^\d{5}-\d{7}-\d$/.test(value) && !/^[0-]+$/.test(value);
export const isMobile = (value: string) => /^03\d{2}-\d{7}$/.test(value);

/** "ayesha  KHAN" → "Ayesha Khan". */
export function titleCase(value: string): string {
  return value
    .trim()
    .replace(/\s+/g, " ")
    .toLowerCase()
    .replace(/(^|[\s.'-])(\p{L})/gu, (_, before: string, letter: string) => before + letter.toUpperCase());
}

export type QueryKind = "empty" | "cnic" | "phone" | "name";

/** What the desk is typing: 13 digits is a CNIC, 11 digits from 03 a phone. */
export function queryKind(query: string): QueryKind {
  const text = query.trim();
  if (!text) return "empty";
  if (!/^[\d\s+-]+$/.test(text)) return "name";
  const digits = digitsOf(text);
  if (digits.length === 13 && !text.startsWith("+") && !digits.startsWith("0092")) return "cnic";
  if (isMobile(formatMobile(text)) && digits.length <= 14) return "phone";
  return "name";
}

export interface PatientSeed {
  cnic?: string;
  phone?: string;
  name?: string;
}

/** Carries what was searched into the create form; a lone number is dropped. */
export function seedFrom(query: string): PatientSeed {
  switch (queryKind(query)) {
    case "cnic":
      return { cnic: formatCnic(query) };
    case "phone":
      return { phone: formatMobile(query) };
    case "name":
      return /\p{L}/u.test(query) ? { name: titleCase(query) } : {};
    default:
      return {};
  }
}
