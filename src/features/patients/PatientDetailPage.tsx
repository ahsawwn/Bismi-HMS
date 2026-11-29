import { useMemo, useState } from "react";
import { format, parseISO } from "date-fns";
import { FileText, Users } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Badge } from "@/shared/components/ui/badge";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { formatMoney } from "@/shared/lib/utils";
import { InvoiceDialog } from "@/features/invoices/components/InvoiceDialog";
import { LabsCard } from "@/features/labs/components/LabsCard";
import { PrescriptionsCard } from "@/features/prescriptions/components/PrescriptionsList";
import { createVisitColumns } from "@/features/visits/components/visit-columns";
import { useVisits } from "@/features/visits/hooks/useVisits";
import type { Invoice } from "@/features/invoices/schemas/invoiceSchema";
import { usePatient } from "./hooks/usePatients";
import { EditPatientButton } from "./components/EditPatientButton";
import { PageContainer } from "@/shared/components/layout/PageContainer";

function ProfileRow({ label, value }: { label: string; value: string | null }) {
  return (
    <div className="flex justify-between gap-4 border-b py-2 text-sm last:border-0">
      <span className="text-muted-foreground">{label}</span>
      <span className="text-right">{value || "—"}</span>
    </div>
  );
}

export default function PatientDetailPage() {
  const { id } = useParams();
  const patientId = Number(id);
  const navigate = useNavigate();
  const { canViewBilling } = usePermissions();
  const patient = usePatient(patientId);
  const visits = useVisits();
  const allVisits = visits.data ?? [];
  const patientVisits = useMemo(
    () => allVisits.filter((visit) => visit.patientId === patientId),
    [allVisits, patientId]
  );
  const invoices = patientVisits.filter((visit) => visit.invoiceNumber);
  const [selectedInvoice, setSelectedInvoice] = useState<Invoice | null>(null);

  if (patient.isPending) {
    return (
      <div className="space-y-4">
        <Skeleton className="h-8 w-64" />
        <Skeleton className="h-48 w-full" />
      </div>
    );
  }

  if (patient.isError || !patient.data) {
    return (
      <EmptyState
        icon={Users}
        title="Could not load patient"
        description={patient.error?.message ?? "Patient not found."}
      />
    );
  }

  const current = patient.data;
  const lastVisit = patientVisits[0]?.createdAt ?? null;

  return (
    <PageContainer max="wide">
      <PageHeader
        title={current.name}
        description="Patient profile and complete clinical history."
        action={<EditPatientButton patient={current} />}
      />
      <div className="grid gap-4 md:grid-cols-3">
        <Card className="md:col-span-2">
          <CardHeader><CardTitle>Profile</CardTitle></CardHeader>
          <CardContent>
            <div className="grid gap-x-8 gap-y-0 sm:grid-cols-2">
              <ProfileRow label="Phone" value={current.phone} />
              <ProfileRow label="Alternate phone" value={current.altPhone} />
              <ProfileRow label="CNIC" value={current.cnic} />
              <ProfileRow label="CNIC reason" value={current.cnicReason} />
              <ProfileRow label="Gender" value={current.gender} />
              <ProfileRow
                label="Date of birth"
                value={current.dateOfBirth ? format(parseISO(current.dateOfBirth), "dd MMM yyyy") : null}
              />
              <ProfileRow label="Age" value={current.ageYears?.toString() ?? null} />
              <ProfileRow label="Blood group" value={current.bloodGroup} />
              <ProfileRow label="Address" value={current.address} />
              <ProfileRow label="Allergies" value={current.allergies} />
              <ProfileRow label="Chronic conditions" value={current.chronicConditions} />
              <ProfileRow label="Notes" value={current.notes} />
            </div>
          </CardContent>
        </Card>
        <div className="grid gap-4">
          <Card>
            <CardHeader><CardTitle>Visits</CardTitle></CardHeader>
            <CardContent className="text-2xl font-semibold">{patientVisits.length}</CardContent>
          </Card>
          <Card>
            <CardHeader><CardTitle>Last visit</CardTitle></CardHeader>
            <CardContent className="text-lg">
              {lastVisit ? format(parseISO(lastVisit), "dd MMM yyyy") : "—"}
            </CardContent>
          </Card>
        </div>
      </div>
      <Tabs defaultValue="visits">
        <TabsList className="flex h-auto flex-wrap gap-1">
          <TabsTrigger value="visits">Visits</TabsTrigger>
          <TabsTrigger value="prescriptions">Prescriptions</TabsTrigger>
          <TabsTrigger value="labs">Labs</TabsTrigger>
          {canViewBilling && <TabsTrigger value="invoices">Invoices</TabsTrigger>}
        </TabsList>
        <TabsContent value="visits">
          {patientVisits.length === 0 ? (
            <EmptyState icon={Users} title="No visits yet" description="Visits linked to this patient will appear here." />
          ) : (
            <DataTable
              columns={createVisitColumns(canViewBilling)}
              data={patientVisits}
              onRowClick={(visit) => navigate(`/visits/${visit.id}`)}
              searchPlaceholder="Search visits…"
            />
          )}
        </TabsContent>
        <TabsContent value="prescriptions">
          <Card>
            <CardContent className="pt-6">
              <PrescriptionsCard patientId={patientId} readOnly />
            </CardContent>
          </Card>
        </TabsContent>
        <TabsContent value="labs">
          <Card>
            <CardContent className="pt-6">
              <LabsCard patientId={patientId} readOnly />
            </CardContent>
          </Card>
        </TabsContent>
        {canViewBilling && (
          <TabsContent value="invoices">
            {invoices.length === 0 ? (
              <EmptyState icon={FileText} title="No invoices yet" description="Invoices are issued automatically when a visit is completed." />
            ) : (
              <Card>
                <CardContent className="space-y-2 pt-4">
                  {invoices.map((visit) => (
                    <div key={visit.id} className="flex items-center justify-between border-b py-2 last:border-0">
                      <button
                        type="button"
                        className="font-medium hover:underline"
                        onClick={() => {
                          if (!visit.invoiceNumber || !visit.invoiceGeneratedAt) return;
                          setSelectedInvoice({
                            ...visit,
                            invoiceNumber: visit.invoiceNumber,
                            invoiceGeneratedAt: visit.invoiceGeneratedAt,
                            totalPaise: visit.totalPaise ?? 0,
                          });
                        }}
                      >
                        {visit.invoiceNumber}
                      </button>
                      <div className="flex items-center gap-3">
                        <span className="tabular-nums">{formatMoney(visit.totalPaise ?? 0)}</span>
                        <Badge variant="outline">{format(parseISO(visit.createdAt), "dd MMM yyyy")}</Badge>
                      </div>
                    </div>
                  ))}
                </CardContent>
              </Card>
            )}
          </TabsContent>
        )}
      </Tabs>
      {canViewBilling && (
        <InvoiceDialog
          invoice={selectedInvoice}
          open={Boolean(selectedInvoice)}
          onOpenChange={(next) => {
            if (!next) setSelectedInvoice(null);
          }}
        />
      )}
    </PageContainer>
  );
}
