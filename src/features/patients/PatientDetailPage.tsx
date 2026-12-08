import { Users } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { hasCapability } from "@/features/auth/lib/permissions";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { PatientBillingTab } from "@/features/patient-billing/components/PatientBillingTab";
import { PatientBloodTab } from "@/features/bloodbank/components/PatientBloodTab";
import { PatientDocumentsTab } from "@/features/documents/components/PatientDocumentsTab";
import { ObstetricTab } from "@/features/gynec/components/ObstetricTab";
import { PregnancyBanner } from "@/features/gynec/components/PregnancyBanner";
import { usePregnancies } from "@/features/gynec/hooks/useGynec";
import { IvTab } from "./components/detail/IvTab";
import { LabsTab } from "./components/detail/LabsTab";
import { NotesTab } from "./components/detail/NotesTab";
import { OverviewTab } from "./components/detail/OverviewTab";
import { PatientHeader } from "./components/detail/PatientHeader";
import { PatientStats } from "./components/detail/PatientStats";
import { PrescriptionsTab } from "./components/detail/PrescriptionsTab";
import { VisitsTab } from "./components/detail/VisitsTab";
import { usePatient, usePatientHistory } from "./hooks/usePatients";

export default function PatientDetailPage() {
  const { id } = useParams();
  // A new key per patient resets the tab and any unsaved note draft.
  return <PatientDetail key={id} patientId={Number(id)} />;
}

const TABS = ["overview", "visits", "billing", "prescriptions", "labs", "iv", "blood", "obstetric", "documents", "notes"];

function PatientDetail({ patientId }: { patientId: number }) {
  const { canViewBilling } = usePermissions();
  const patient = usePatient(patientId);
  const history = usePatientHistory(patientId);
  const { user } = useAuth();
  const pregnancies = usePregnancies(patientId, hasCapability(user, "clinical_read"));
  const hasObstetric = (pregnancies.data?.length ?? 0) > 0;
  const navigate = useNavigate();
  const { tab: param } = useParams();
  // The tab lives in the URL, so /patients/:id/billing can be linked to.
  const allowed = (name: string) => (name !== "billing" || canViewBilling) && (name !== "obstetric" || hasObstetric);
  const tab = param && TABS.includes(param) && allowed(param) ? param : "overview";
  const setTab = (next: string) =>
    void navigate(next === "overview" ? `/patients/${patientId}` : `/patients/${patientId}/${next}`, { replace: true });

  if (patient.isPending || history.isPending) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-48 w-full" />
      </div>
    );
  }
  if (patient.isError || history.isError) {
    return (
      <EmptyState
        icon={Users}
        title="Could not load patient"
        description={patient.error?.message ?? history.error?.message ?? "Patient not found."}
      />
    );
  }

  const fileName = `patient-${patientId}`;
  return (
    <PageContainer max="wide">
      <PatientHeader patient={patient.data} onOpenBilling={() => setTab("billing")} />
      <PregnancyBanner pregnancies={pregnancies.data ?? []} onOpen={() => setTab("obstetric")} />
      <PatientStats history={history.data} />
      <Tabs value={tab} onValueChange={setTab}>
        <TabsList className="flex h-auto flex-wrap gap-1">
          <TabsTrigger value="overview">Overview</TabsTrigger>
          <TabsTrigger value="visits">Visits</TabsTrigger>
          {canViewBilling && <TabsTrigger value="billing">Billing</TabsTrigger>}
          <TabsTrigger value="prescriptions">Prescriptions</TabsTrigger>
          <TabsTrigger value="labs">Labs</TabsTrigger>
          <TabsTrigger value="iv">IV Orders</TabsTrigger>
          <TabsTrigger value="blood">Blood</TabsTrigger>
          {hasObstetric && <TabsTrigger value="obstetric">Obstetric</TabsTrigger>}
          <TabsTrigger value="documents">Documents</TabsTrigger>
          <TabsTrigger value="notes">Notes</TabsTrigger>
        </TabsList>
        <TabsContent value="overview">
          <OverviewTab patientId={patientId} history={history.data} onOpenTab={setTab} />
        </TabsContent>
        <TabsContent value="visits">
          <VisitsTab visits={history.data.visits} billing={canViewBilling} fileName={fileName} />
        </TabsContent>
        {canViewBilling && (
          <TabsContent value="billing">
            <PatientBillingTab patientId={patientId} />
          </TabsContent>
        )}
        <TabsContent value="prescriptions">
          <PrescriptionsTab patientId={patientId} fileName={fileName} />
        </TabsContent>
        <TabsContent value="labs">
          <LabsTab patientId={patientId} fileName={fileName} />
        </TabsContent>
        <TabsContent value="iv">
          <IvTab patientId={patientId} fileName={fileName} />
        </TabsContent>
        <TabsContent value="blood">
          <PatientBloodTab patientId={patientId} />
        </TabsContent>
        {hasObstetric && (
          <TabsContent value="obstetric">
            <ObstetricTab patientId={patientId} bloodGroup={patient.data.bloodGroup ?? null} />
          </TabsContent>
        )}
        <TabsContent value="documents">
          <PatientDocumentsTab patientId={patientId} />
        </TabsContent>
        <TabsContent value="notes">
          <NotesTab patient={patient.data} />
        </TabsContent>
      </Tabs>
    </PageContainer>
  );
}
