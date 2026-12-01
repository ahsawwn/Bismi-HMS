import type { ColumnDef } from "@tanstack/react-table";

import { usePatientPrescriptions } from "@/features/prescriptions/hooks/usePrescriptions";
import type { Prescription } from "@/features/prescriptions/schemas/prescriptionSchema";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { dateColumn, isoDay, medicinesLine, optionsOf, textColumn } from "./columns";

const columns: ColumnDef<Prescription>[] = [
  dateColumn("createdAt", "Date", (row) => isoDay(row.createdAt)),
  textColumn("doctorName", "Doctor", (row) => row.doctorName),
  textColumn("diagnosis", "Diagnosis", (row) => row.diagnosis, "line-clamp-2"),
  textColumn("medicines", "Medicines", medicinesLine, "line-clamp-2"),
];

export function PrescriptionsTab({ patientId, fileName }: { patientId: number; fileName: string }) {
  const prescriptions = usePatientPrescriptions(patientId);
  const rows = prescriptions.data ?? [];
  if (prescriptions.isError) {
    return <p className="text-sm text-destructive">{prescriptions.error.message}</p>;
  }
  return (
    <DataTable
      columns={columns}
      data={rows}
      isLoading={prescriptions.isPending}
      searchPlaceholder="Search prescriptions…"
      facetedFilters={[
        { columnId: "doctorName", title: "Doctor", options: optionsOf(rows.map((row) => row.doctorName)) },
      ]}
      renderExpanded={(row) => <PrescriptionDetail prescription={row} />}
      csv={{
        filename: `${fileName}-prescriptions.csv`,
        header: ["Date", "Visit", "Doctor", "Diagnosis", "Medicines", "Advice", "Follow-up"],
        row: (row) => [
          isoDay(row.createdAt),
          String(row.visitId),
          row.doctorName ?? "",
          row.diagnosis ?? "",
          row.items
            .map((item) => [item.medicineName, item.dosage, item.frequency].filter(Boolean).join(" "))
            .join("; "),
          row.advice ?? "",
          row.followUpOn ?? "",
        ],
      }}
    />
  );
}

function PrescriptionDetail({ prescription }: { prescription: Prescription }) {
  const notes = [
    ["Complaints", prescription.complaints],
    ["Diagnosis", prescription.diagnosis],
    ["Advice", prescription.advice],
    ["Follow-up", prescription.followUpOn],
  ].filter((note) => note[1]);
  return (
    <div className="space-y-3 text-sm">
      <ul className="space-y-1">
        {prescription.items.map((item) => (
          <li key={item.id}>
            <span className="font-medium">{item.medicineName}</span>{" "}
            <span className="text-muted-foreground">
              {[
                item.dosage,
                item.frequency,
                item.durationDays === null ? null : `${item.durationDays} days`,
                item.instructions,
              ]
                .filter(Boolean)
                .join(" · ")}
            </span>
          </li>
        ))}
      </ul>
      {notes.map(([label, value]) => (
        <p key={label}>
          <span className="text-muted-foreground">{label}: </span>
          {value}
        </p>
      ))}
    </div>
  );
}
