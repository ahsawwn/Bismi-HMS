import type { ColumnDef } from "@tanstack/react-table";

import { usePatientIvRecordings } from "@/features/iv/hooks/useIv";
import type { IvRecording } from "@/features/iv/schemas/ivSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { dateColumn, isoDay, textColumn } from "./columns";

const columns: ColumnDef<IvRecording>[] = [
  dateColumn("createdAt", "Date", (row) => isoDay(row.createdAt)),
  textColumn("medicineName", "Medicine", (row) => row.medicineName, "font-medium"),
  textColumn("dosage", "Dosage", (row) => row.dosage),
  textColumn("frequency", "Frequency", (row) => row.frequency),
  textColumn("reason", "Reason", (row) => row.reason, "line-clamp-2"),
  textColumn("doctorName", "Doctor", (row) => row.doctorName),
];

export function IvTab({ patientId, fileName }: { patientId: number; fileName: string }) {
  const recordings = usePatientIvRecordings(patientId);
  if (recordings.isError) return <p className="text-sm text-destructive">{recordings.error.message}</p>;
  return (
    <DataTable
      columns={columns}
      data={recordings.data ?? []}
      isLoading={recordings.isPending}
      searchPlaceholder="Search IV orders…"
      csv={{
        filename: `${fileName}-iv-orders.csv`,
        header: ["Date", "Visit", "Medicine", "Dosage", "Frequency", "Reason", "Doctor"],
        row: (row) => [
          isoDay(row.createdAt),
          String(row.visitId),
          row.medicineName,
          row.dosage ?? "",
          row.frequency ?? "",
          row.reason ?? "",
          row.doctorName,
        ],
      }}
    />
  );
}
