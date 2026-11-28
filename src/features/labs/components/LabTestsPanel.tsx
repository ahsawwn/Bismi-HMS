import { useState } from "react";
import { FlaskConical, Pencil } from "lucide-react";

import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { LabTestDialog } from "./LabTestDialog";
import { labTestColumns } from "./lab-columns";
import { useLabTests } from "../hooks/useLabs";
import type { LabTest } from "../schemas/labSchema";

export function LabTestsPanel({
  tests,
  canManage,
  canViewBilling,
  showAddButton = true,
}: {
  tests: ReturnType<typeof useLabTests>;
  canManage: boolean;
  canViewBilling: boolean;
  showAddButton?: boolean;
}) {
  const [editingTest, setEditingTest] = useState<LabTest | null>(null);

  if (!tests.isPending && tests.data?.length === 0) {
    return (
      <EmptyState
        icon={FlaskConical}
        title="No lab tests yet"
        description={canManage ? "Add tests to the catalog to start ordering." : "Ask a manager to add tests."}
        action={canManage ? <LabTestDialog /> : undefined}
      />
    );
  }

  return (
    <>
      {canManage && showAddButton && (
        <div className="flex justify-end">
          <LabTestDialog />
        </div>
      )}
      <DataTable
        columns={labTestColumns(canManage, setEditingTest, canViewBilling)}
        data={tests.data ?? []}
        isLoading={tests.isPending}
        searchKey="name"
        searchPlaceholder="Search tests…"
        rowActionsLabel="Test actions"
        rowActions={(test) =>
          canManage
            ? [{
                label: "Edit test",
                icon: <Pencil />,
                onSelect: () => setEditingTest(test),
              }]
            : []
        }
      />
      {editingTest && (
        <LabTestDialog
          key={editingTest.id}
          test={editingTest}
          open
          onOpenChange={(next) => { if (!next) setEditingTest(null); }}
        />
      )}
    </>
  );
}
