import { useNavigate } from "react-router-dom";
import { Stethoscope } from "lucide-react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, DESK_ROLES } from "@/features/auth/lib/roles";
import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { NewVisitDialog } from "./components/NewVisitDialog";
import { createVisitColumns } from "./components/visit-columns";
import { useVisits } from "./hooks/useVisits";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function VisitsPage() {
  const visits = useVisits();
  const navigate = useNavigate();
  const { user } = useAuth();
  const { canViewBilling } = usePermissions();
  const canRegisterVisit = canAccess(user?.role, DESK_ROLES);

  if (visits.isError) {
    return <EmptyState icon={Stethoscope} title="Could not load visits" description={visits.error.message} />;
  }

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Visits"
        description="Patients seen during the current and previous shifts."
        action={canRegisterVisit ? <NewVisitDialog /> : undefined}
      />
      <DataTable
        columns={createVisitColumns(canViewBilling)}
        data={visits.data ?? []}
        isLoading={visits.isPending}
        searchKey="patientName"
        searchPlaceholder="Search patients…"
        facetedFilters={[
          {
            columnId: "status",
            title: "Status",
            options: [
              { label: "Open", value: "open" },
              { label: "Completed", value: "completed" },
              { label: "Cancelled", value: "cancelled" },
            ],
          },
        ]}
        onRowClick={(visit) => navigate(`/visits/${visit.id}`)}
        rowActionsLabel="Visit actions"
        rowActions={(visit) => [
          {
            label: "Open visit",
            icon: <Stethoscope />,
            onSelect: () => navigate(`/visits/${visit.id}`),
          },
        ]}
      />
    </PageContainer>
  );
}
