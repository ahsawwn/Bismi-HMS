import { format, isValid, parseISO } from "date-fns";

/** Server stamps are UTC `YYYY-MM-DD HH:MM:SS`; shown in local time. */
export function utcStamp(value: string | null | undefined): string {
  if (!value) return "—";
  const date = parseISO(`${value.replace(" ", "T")}Z`);
  return isValid(date) ? format(date, "dd MMM, h:mm a") : value;
}
