import type { ColumnDef } from "@tanstack/react-table";

import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import type { RowContextAction } from "@/shared/components/ui/row-context-menu";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { cn, formatMoney } from "@/shared/lib/utils";
import { componentLabel, expiryText, expiryTone, label, localStamp, statusKind } from "../lib/bloodbank";
import type { BloodUnit } from "../schemas/bloodbankSchema";
import { ActionsMenu } from "./ActionsMenu";

export function unitColumns(
  actions: (row: BloodUnit) => RowContextAction[],
  warningDays: number,
  showCost: boolean,
): ColumnDef<BloodUnit>[] {
  const columns: ColumnDef<BloodUnit>[] = [
    {
      accessorKey: "bagNumber",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Bag #" />,
      cell: ({ row }) => <span className="font-medium">{row.original.bagNumber}</span>,
    },
    { accessorKey: "bloodGroup", header: "Group", cell: ({ row }) => <span className="font-semibold">{row.original.bloodGroup}</span> },
    { accessorKey: "component", header: "Component", cell: ({ row }) => componentLabel(row.original.component) },
    {
      accessorKey: "expiryOn",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Expiry" />,
      cell: ({ row }) => {
        const unit = row.original;
        const live = ["available", "reserved", "crossmatched", "issued"].includes(unit.status);
        return (
          <div className="tabular">
            <p>{formatDisplayDate(unit.expiryOn)}</p>
            {live && <p className={cn("text-xs", expiryTone(unit.daysToExpiry, warningDays))}>{expiryText(unit.daysToExpiry)}</p>}
          </div>
        );
      },
    },
    {
      accessorKey: "status",
      header: "Status",
      cell: ({ row }) => (
        <div>
          <StatusBadge status={statusKind(row.original.status)} label={label(row.original.status)} />
          {row.original.statusReason && <p className="mt-0.5 text-xs text-muted-foreground">{row.original.statusReason}</p>}
        </div>
      ),
    },
    {
      id: "source",
      header: "Source",
      cell: ({ row }) => (
        <div className="text-xs">
          <p>{row.original.sourceBloodBank ?? "—"}{row.original.sourceRef && ` · ${row.original.sourceRef}`}</p>
          <p className="text-muted-foreground">{localStamp(row.original.receivedAt)} · {row.original.receivedByName ?? ""}</p>
        </div>
      ),
    },
  ];
  if (showCost) {
    columns.push({
      id: "cost",
      header: () => <span className="block text-right">Cost</span>,
      cell: ({ row }) => <span className="tabular block text-right">{formatMoney(row.original.costPaise ?? 0)}</span>,
    });
  }
  columns.push({
    id: "actions",
    cell: ({ row }) => <ActionsMenu actions={actions(row.original)} label={`Actions for bag ${row.original.bagNumber}`} />,
  });
  return columns;
}
