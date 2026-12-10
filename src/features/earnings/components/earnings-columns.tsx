import type { ColumnDef } from "@tanstack/react-table";

import { Badge } from "@/shared/components/ui/badge";
import { formatMoney } from "@/shared/lib/utils";
import type { EarningsRow } from "../schemas/earningsSchema";

function money(value: number, muted = false) {
  return <span className={muted && value === 0 ? "tabular text-muted-foreground" : "tabular"}>{formatMoney(value)}</span>;
}

function share(value: number, percent: number) {
  if (percent <= 0) return <span className="text-muted-foreground">—</span>;
  return (
    <span className="tabular">
      {formatMoney(value)} <span className="text-xs text-muted-foreground">({percent}%)</span>
    </span>
  );
}

export function roleLabel(row: EarningsRow): string {
  if (row.subjectType === "doctor") return "Doctor";
  return row.role === "technician" ? "Lab tech" : row.role.charAt(0).toUpperCase() + row.role.slice(1);
}

export const earningsColumns: ColumnDef<EarningsRow>[] = [
  {
    accessorKey: "name",
    header: "Doctor / Staff",
    cell: ({ row }) => (
      <div className="flex items-center gap-2">
        <span className="font-medium">{row.original.name}</span>
        {!row.original.shareEnabled && <Badge variant="outline">Base only</Badge>}
      </div>
    ),
  },
  { id: "role", header: "Role", accessorFn: roleLabel },
  {
    id: "consultBilled",
    header: "Consult billed",
    cell: ({ row }) => (row.original.subjectType === "doctor" ? money(row.original.consultationBilledPaise, true) : "—"),
  },
  {
    id: "consultShare",
    header: "Consult share",
    cell: ({ row }) => share(row.original.consultationSharePaise, row.original.consultationPercent),
  },
  { id: "labBilled", header: "Lab billed", cell: ({ row }) => money(row.original.labBilledPaise, true) },
  { id: "labShare", header: "Lab share", cell: ({ row }) => share(row.original.labSharePaise, row.original.labPercent) },
  {
    id: "homeShare",
    header: "Home visit share",
    cell: ({ row }) => share(row.original.homeVisitSharePaise, row.original.homeVisitPercent),
  },
  {
    id: "base",
    header: "Base (monthly)",
    cell: ({ row }) => money(row.original.baseSalaryMonthlyPaise, true),
  },
  {
    accessorKey: "totalSharePaise",
    header: "Total today",
    cell: ({ row }) => <span className="font-semibold tabular">{formatMoney(row.original.totalSharePaise)}</span>,
  },
];

export const earningsCsv = (date: string) => ({
  filename: `earnings-${date}.csv`,
  header: ["Name", "Role", "Consult billed", "Consult share", "Lab billed", "Lab share", "Home visit billed",
    "Home visit share", "Base monthly", "Total share"],
  row: (r: EarningsRow) =>
    [r.name, roleLabel(r), r.consultationBilledPaise, r.consultationSharePaise, r.labBilledPaise, r.labSharePaise,
      r.homeVisitBilledPaise, r.homeVisitSharePaise, r.baseSalaryMonthlyPaise, r.totalSharePaise].map((v) =>
      typeof v === "number" ? (v / 100).toFixed(2) : v,
    ),
});
