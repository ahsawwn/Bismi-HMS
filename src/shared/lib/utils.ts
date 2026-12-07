import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}

const pkrFormatter = new Intl.NumberFormat("en-PK", {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

/** Money is stored as integer paisa (1/100 PKR) and displayed as Pakistani rupees. */
export function formatMoney(paise: number): string {
  return `Rs ${pkrFormatter.format(paise / 100)}`;
}

/** `formatMoney` as printed on PDFs: `Rs. 1,234.50` (docs/pdf-design-system.md). */
export function formatPdfMoney(paise: number): string {
  return formatMoney(paise).replace(/^Rs /, "Rs. ");
}

/** `"2026-11"` -> `"November 2026"`. */
export function formatMonth(month: string): string {
  const [year, monthNumber] = month.split("-").map(Number);
  return new Intl.DateTimeFormat("en-PK", {
    month: "long",
    year: "numeric",
    timeZone: "UTC",
  }).format(new Date(Date.UTC(year, monthNumber - 1, 1)));
}
