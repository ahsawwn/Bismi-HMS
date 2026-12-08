import { FileText } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useOpenDocument, usePatientDocuments } from "../hooks/useDocuments";
import { kindLabel } from "../lib/documentKinds";
import type { SavedDocument } from "../schemas/documentSchema";
import { documentColumns } from "./documentColumns";

/** Every PDF filed for this patient, newest first; a row opens in the system viewer. */
export function PatientDocumentsTab({ patientId }: { patientId: number }) {
  const documents = usePatientDocuments(patientId);
  const open = useOpenDocument();
  const { canDelete } = usePermissions();
  const openDoc = (doc: SavedDocument) =>
    open.mutate(doc, { onError: (error) => toast.error(error.message) });

  if (documents.isPending) return <Skeleton className="h-48 w-full" />;
  if (documents.isError) {
    return <EmptyState icon={FileText} title="Could not load documents" description={documents.error.message} />;
  }
  if (documents.data.length === 0) {
    return (
      <EmptyState
        icon={FileText}
        title="No documents saved yet"
        description="Generate a prescription or report and it is filed here."
      />
    );
  }
  const kinds = [...new Set(documents.data.map((doc) => doc.kind))].sort();
  return (
    <DataTable
      columns={documentColumns(openDoc, canDelete)}
      data={documents.data}
      searchKey="ref"
      searchPlaceholder="Search by visit…"
      facetedFilters={[
        { columnId: "kind", title: "Kind", options: kinds.map((kind) => ({ label: kindLabel(kind), value: kind })) },
      ]}
      onRowClick={openDoc}
    />
  );
}
