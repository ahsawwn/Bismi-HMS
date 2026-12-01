import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import type { Prescription } from "@/features/prescriptions/schemas/prescriptionSchema";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";

/** A UTC server stamp as a local day. */
export const day = (stamp: string) => format(parseUtcStamp(stamp), "dd MMM yyyy");
export const isoDay = (stamp: string) => format(parseUtcStamp(stamp), "yyyy-MM-dd");

export function medicinesLine(prescription: Prescription): string {
  return prescription.items.map((item) => item.medicineName).join(", ");
}

/** A sortable text column; `value` is also what search and facets look at. */
export function textColumn<T>(
  id: string,
  title: string,
  value: (row: T) => string | string[] | null | undefined,
  className?: string,
): ColumnDef<T> {
  return {
    id,
    accessorFn: (row) => value(row) ?? "",
    header: ({ column }) => <DataTableColumnHeader column={column} title={title} />,
    cell: ({ getValue }) => {
      const found = getValue<string | string[]>();
      const text = Array.isArray(found) ? found.join(", ") : found;
      return <span className={className}>{text || "—"}</span>;
    },
  };
}

/** Sorts by the ISO day and shows it as "01 Dec 2026". */
export function dateColumn<T>(id: string, title: string, iso: (row: T) => string): ColumnDef<T> {
  return {
    id,
    accessorFn: iso,
    header: ({ column }) => <DataTableColumnHeader column={column} title={title} />,
    cell: ({ getValue }) => format(parseISO(getValue<string>()), "dd MMM yyyy"),
  };
}

export function moneyColumn<T>(
  id: string,
  title: string,
  paise: (row: T) => number | undefined,
): ColumnDef<T> {
  return {
    id,
    accessorFn: (row) => paise(row) ?? 0,
    header: ({ column }) => <DataTableColumnHeader column={column} title={title} />,
    cell: ({ getValue }) => <span className="tabular">{formatMoney(getValue<number>())}</span>,
  };
}

/** Distinct values of a column as filter options. */
export function optionsOf(values: (string | null)[]) {
  const distinct = [...new Set(values.filter((value): value is string => Boolean(value)))].sort();
  return distinct.map((value) => ({ label: value, value }));
}
