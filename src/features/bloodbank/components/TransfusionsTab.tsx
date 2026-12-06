import { useState } from "react";
import type { ColumnDef } from "@tanstack/react-table";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { DatePicker } from "@/shared/components/ui/date-picker";
import { Label } from "@/shared/components/ui/label";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useBloodSettings, useTransfusions } from "../hooks/useBloodBank";
import { componentLabel, localStamp, REACTION_LABEL } from "../lib/bloodbank";
import type { Transfusion } from "../schemas/bloodbankSchema";
import { TransfusionDetailDialog } from "./TransfusionDetailDialog";

const columns: ColumnDef<Transfusion>[] = [
  { accessorKey: "patientName", header: "Patient", cell: ({ row }) => <span className="font-medium">{row.original.patientName}</span> },
  {
    id: "unit",
    header: "Unit",
    cell: ({ row }) => `Bag ${row.original.bagNumber} · ${row.original.bloodGroup} ${componentLabel(row.original.component)}`,
  },
  { accessorKey: "startedAt", header: "Started", cell: ({ row }) => <span className="tabular">{localStamp(row.original.startedAt)}</span> },
  {
    accessorKey: "endedAt",
    header: "Ended",
    cell: ({ row }) => row.original.endedAt
      ? <span className="tabular">{localStamp(row.original.endedAt)}</span>
      : <StatusBadge status="pending" label="running" />,
  },
  {
    accessorKey: "reaction",
    header: "Reaction",
    cell: ({ row }) => {
      const { reaction, reviewedAt } = row.original;
      if (!reaction) return <span className="text-muted-foreground">None</span>;
      return (
        <div className="flex flex-wrap gap-1">
          <StatusBadge status="overdue" label={REACTION_LABEL[reaction] ?? reaction} />
          <StatusBadge status={reviewedAt ? "finalized" : "pending"} label={reviewedAt ? "reviewed" : "review due"} />
        </div>
      );
    },
  },
  { accessorKey: "startedByName", header: "Nurse", cell: ({ row }) => row.original.startedByName },
];

/** All transfusions, or (reactionsOnly) the reaction log with its admin review. */
export function TransfusionsTab({ reactionsOnly = false }: { reactionsOnly?: boolean }) {
  const settings = useBloodSettings();
  const [from, setFrom] = useState<string | null>(null);
  const [to, setTo] = useState<string | null>(null);
  const [unreviewed, setUnreviewed] = useState(false);
  const rows = useTransfusions({ from, to, reactionOnly: reactionsOnly, unreviewedOnly: reactionsOnly && unreviewed });
  const [open, setOpen] = useState<Transfusion | null>(null);

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-center justify-end gap-2">
        {reactionsOnly && settings.data?.requireReactionReview && (
          <Label className="mr-auto flex items-center gap-2 text-sm font-normal">
            <Checkbox checked={unreviewed} onCheckedChange={(value) => setUnreviewed(value === true)} />
            Only reactions awaiting review
          </Label>
        )}
        <DatePicker value={from} onChange={setFrom} placeholder="From" clearable maxDate="today" className="w-40" />
        <DatePicker value={to} onChange={setTo} placeholder="To" clearable maxDate="today" className="w-40" />
      </div>
      <DataTable
        columns={columns}
        data={rows.data ?? []}
        isLoading={rows.isPending}
        searchKey="patientName"
        searchPlaceholder="Search patient…"
        onRowClick={setOpen}
      />
      {rows.isError && <p className="text-sm text-destructive">{rows.error.message}</p>}
      {open && <TransfusionDetailDialog transfusion={open} onClose={() => setOpen(null)} />}
    </div>
  );
}
