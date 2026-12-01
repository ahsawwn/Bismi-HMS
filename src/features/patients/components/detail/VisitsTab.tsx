import type { ColumnDef } from "@tanstack/react-table";
import { Link, useNavigate } from "react-router-dom";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { rupeesFromPaise } from "@/shared/components/ui/money-input";
import type { PatientVisit } from "../../schemas/patientHistorySchema";
import { dateColumn, moneyColumn, textColumn } from "./columns";

const status: ColumnDef<PatientVisit> = {
  ...textColumn<PatientVisit>("status", "Status", (visit) => visit.status),
  cell: ({ row }) => (
    <Badge variant="outline" className="capitalize">{row.original.status}</Badge>
  ),
};

const actions: ColumnDef<PatientVisit> = {
  id: "actions",
  header: () => <span className="sr-only">Actions</span>,
  cell: ({ row }) => (
    <Button asChild size="sm" variant="ghost">
      <Link to={`/visits/${row.original.id}`} onClick={(event) => event.stopPropagation()}>
        Open
      </Link>
    </Button>
  ),
};

/** Every visit, newest first; money only for roles that may see it. */
export function VisitsTab({
  visits,
  billing,
  fileName,
}: {
  visits: PatientVisit[];
  billing: boolean;
  fileName: string;
}) {
  const navigate = useNavigate();
  const columns: ColumnDef<PatientVisit>[] = [
    dateColumn("businessDate", "Date", (visit) => visit.businessDate),
    textColumn("token", "Token", (visit) => visit.tokenLabel),
    textColumn("doctor", "Doctor", (visit) => visit.doctorName),
    textColumn("complaint", "Chief complaint", (visit) => visit.chiefComplaint, "line-clamp-2"),
    ...(billing ? [moneyColumn<PatientVisit>("total", "Total", (visit) => visit.totalPaise)] : []),
    status,
    actions,
  ];
  return (
    <DataTable
      columns={columns}
      data={visits}
      searchPlaceholder="Search visits…"
      onRowClick={(visit) => navigate(`/visits/${visit.id}`)}
      csv={{
        filename: `${fileName}-visits.csv`,
        header: ["Date", "Visit", "Token", "Doctor", "Chief complaint", "Status", ...(billing ? ["Total (PKR)"] : [])],
        row: (visit) => [
          visit.businessDate,
          String(visit.id),
          visit.tokenLabel ?? "",
          visit.doctorName ?? "",
          visit.chiefComplaint ?? "",
          visit.status,
          ...(billing ? [rupeesFromPaise(visit.totalPaise ?? 0)] : []),
        ],
      }}
    />
  );
}
