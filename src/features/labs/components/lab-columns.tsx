import type { ColumnDef } from "@tanstack/react-table";
import { format, parseISO } from "date-fns";
import { MoreHorizontal } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/shared/components/ui/dropdown-menu";
import { PatientCnic } from "@/shared/components/ui/copy-text";
import { DataTableColumnHeader } from "@/shared/components/data-table/DataTableColumnHeader";
import { formatMoney } from "@/shared/lib/utils";
import type { LabOrderSummary, LabProfile, LabTest } from "../schemas/labSchema";

const statusVariant: Record<string, "default" | "secondary" | "outline"> = {
  ordered: "outline",
  in_progress: "secondary",
  completed: "default",
  cancelled: "outline",
};

const priceColumns: ColumnDef<LabTest>[] = [
  {
    accessorKey: "pricePaise",
    header: "Price",
    cell: ({ row }) => (
      <span className="font-medium tabular-nums">
        {formatMoney(row.original.pricePaise ?? 0)}
      </span>
    ),
  },
];

export function labTestColumns(
  canManage: boolean,
  onEdit: (test: LabTest) => void,
  showPrices: boolean
): ColumnDef<LabTest>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Test" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.getValue("name")}</p>
          {row.original.category && (
            <p className="text-xs text-muted-foreground">{row.original.category}</p>
          )}
        </div>
      ),
    },
    {
      accessorKey: "sampleType",
      header: "Sample",
      cell: ({ row }) => row.getValue<string | null>("sampleType") ?? "—",
    },
    ...(showPrices ? priceColumns : []),
    {
      accessorKey: "active",
      header: "Status",
      cell: ({ row }) => (
        <Badge variant={row.getValue<boolean>("active") ? "default" : "outline"}>
          {row.getValue<boolean>("active") ? "Active" : "Inactive"}
        </Badge>
      ),
    },
    ...(canManage
      ? [
          {
            id: "actions",
            header: "",
            cell: ({ row }: { row: { original: LabTest } }) => (
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button size="icon-sm" variant="ghost" aria-label="Test actions">
                    <MoreHorizontal />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  <DropdownMenuItem onClick={() => onEdit(row.original)}>Edit test</DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            ),
          } as ColumnDef<LabTest>,
        ]
      : []),
  ];
}

export function labProfileColumns(
  canManage: boolean,
  onEdit: (profile: LabProfile) => void,
  showPrices: boolean
): ColumnDef<LabProfile>[] {
  return [
    {
      accessorKey: "name",
      header: ({ column }) => <DataTableColumnHeader column={column} title="Profile" />,
      cell: ({ row }) => (
        <div>
          <p className="font-medium">{row.getValue("name")}</p>
          {row.original.description && (
            <p className="text-xs text-muted-foreground">{row.original.description}</p>
          )}
        </div>
      ),
    },
    {
      accessorKey: "testCount",
      header: "Tests",
      cell: ({ row }) => (
        <Badge variant="secondary" className="tabular-nums">
          {row.getValue<number>("testCount")}
        </Badge>
      ),
    },
    {
      accessorKey: "sampleType",
      header: "Sample",
      cell: ({ row }) => row.getValue<string | null>("sampleType") ?? "—",
    },
    ...(showPrices
      ? [
          {
            id: "pricePaise",
            header: "Price",
            cell: ({ row }: { row: { original: LabProfile } }) => (
              <span className="font-medium tabular-nums">
                {formatMoney(row.original.pricePaise ?? 0)}
              </span>
            ),
          } as ColumnDef<LabProfile>,
        ]
      : []),
    {
      accessorKey: "active",
      header: "Status",
      cell: ({ row }) => (
        <Badge variant={row.getValue<boolean>("active") ? "default" : "outline"}>
          {row.getValue<boolean>("active") ? "Active" : "Inactive"}
        </Badge>
      ),
    },
    ...(canManage
      ? [
          {
            id: "actions",
            header: "",
            cell: ({ row }: { row: { original: LabProfile } }) => (
              <DropdownMenu>
                <DropdownMenuTrigger asChild>
                  <Button size="icon-sm" variant="ghost" aria-label="Profile actions">
                    <MoreHorizontal />
                  </Button>
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end">
                  <DropdownMenuItem onClick={() => onEdit(row.original)}>
                    Edit profile
                  </DropdownMenuItem>
                </DropdownMenuContent>
              </DropdownMenu>
            ),
          } as ColumnDef<LabProfile>,
        ]
      : []),
  ];
}

export function labOrderColumns(
  onOpen: (id: number) => void
): ColumnDef<LabOrderSummary>[] {
  return [
  {
    accessorKey: "id",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Order" />,
    cell: ({ row }) => <span className="font-medium">#{row.getValue("id")}</span>,
  },
  {
    accessorKey: "patientName",
    header: ({ column }) => <DataTableColumnHeader column={column} title="Patient" />,
    cell: ({ row }) => (
      <div className="flex flex-col items-start">
        <Button
          size="sm"
          variant="link"
          className="h-auto p-0"
          onClick={() => onOpen(row.original.id)}
        >
          {row.getValue<string | null>("patientName") ?? "Unknown patient"}
        </Button>
        <PatientCnic cnic={row.original.patientCnic} />
      </div>
    ),
  },
  {
    accessorKey: "status",
    header: "Status",
    cell: ({ row }) => (
      <Badge variant={statusVariant[row.getValue<string>("status")] ?? "outline"} className="capitalize">
        {row.getValue<string>("status").replace("_", " ")}
      </Badge>
    ),
  },
  {
    accessorKey: "testCount",
    header: "Tests",
    cell: ({ row }) => row.getValue<number>("testCount"),
  },
  {
    accessorKey: "orderedAt",
    header: "Ordered",
    cell: ({ row }) => format(parseISO(row.getValue<string>("orderedAt")), "dd MMM, h:mm a"),
  },
  ];
}
