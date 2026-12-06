import { useState } from "react";
import { format } from "date-fns";
import { BedDouble, Building2, ClipboardList, UsersRound } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { IvPendingPanel } from "@/features/iv/components/IvPendingPanel";
import { DataTable } from "@/shared/components/data-table/DataTable";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card, CardContent } from "@/shared/components/ui/card";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/components/ui/tabs";
import {
  AdmissionActionDialog,
  type AdmissionAction,
} from "./components/AdmissionActionDialog";
import { AdmitDialog } from "./components/AdmitDialog";
import { BedDialog } from "./components/BedDialog";
import { WardDialog } from "./components/WardDialog";
import {
  admissionColumns,
  bedColumns,
  wardColumns,
} from "./components/ipd-columns";
import {
  useAdmissions,
  useBedTransfers,
  useBeds,
  useIpdSummary,
  useWards,
} from "./hooks/useIpd";
import type { Admission, Bed, Ward } from "./schemas/ipdSchema";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { AdmissionNursingDialog } from "@/features/nursing/components/AdmissionNursingDialog";

export default function IpdPage() {
  const { canManageIpd, canViewBilling } = usePermissions();
  const wards = useWards();
  const beds = useBeds();
  const admissions = useAdmissions();
  const transfers = useBedTransfers();
  const summary = useIpdSummary();
  const [editingWard, setEditingWard] = useState<Ward | null>(null);
  const [editingBed, setEditingBed] = useState<Bed | null>(null);
  const [action, setAction] = useState<{ mode: AdmissionAction; admission: Admission } | null>(null);
  const [recordFor, setRecordFor] = useState<Admission | null>(null);

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Inpatient care"
        description="Wards, beds and indoor stays. Discharge or transfer from the admissions board."
        action={canManageIpd ? <AdmitDialog beds={beds.data ?? []} /> : undefined}
      />

      <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Active admissions</p>
            <p className="text-2xl font-semibold tabular-nums">{summary.data?.activeAdmissions ?? 0}</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Available beds</p>
            <p className="text-2xl font-semibold tabular-nums">{summary.data?.availableBeds ?? 0}</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Occupied beds</p>
            <p className="text-2xl font-semibold tabular-nums">{summary.data?.occupiedBeds ?? 0}</p>
          </CardContent>
        </Card>
        <Card>
          <CardContent className="pt-6">
            <p className="text-sm text-muted-foreground">Maintenance</p>
            <p className="text-2xl font-semibold tabular-nums">{summary.data?.maintenanceBeds ?? 0}</p>
          </CardContent>
        </Card>
      </div>

      <Tabs defaultValue="admissions">
        <TabsList>
          <TabsTrigger value="admissions">Admissions</TabsTrigger>
          <TabsTrigger value="beds">Beds</TabsTrigger>
          <TabsTrigger value="wards">Wards</TabsTrigger>
          <TabsTrigger value="transfers">Transfers</TabsTrigger>
          {canManageIpd && <TabsTrigger value="iv-admissions">IV → IPD</TabsTrigger>}
        </TabsList>

        <TabsContent value="admissions" className="space-y-4">
          {!admissions.isPending && admissions.data?.length === 0 ? (
            <EmptyState
              icon={UsersRound}
              title="No admissions"
              description={canManageIpd ? "Admit a patient to assign their first bed." : "No indoor patients are currently recorded."}
            />
          ) : (
            <DataTable
              columns={admissionColumns(
                canManageIpd,
                (admission) => setAction({ mode: "discharge", admission }),
                (admission) => setAction({ mode: "transfer", admission }),
                canViewBilling,
                setRecordFor,
              )}
              data={admissions.data ?? []}
              isLoading={admissions.isPending}
              searchKey="patientName"
              searchPlaceholder="Search admissions…"
              facetedFilters={[{
                columnId: "status",
                title: "Status",
                options: ["admitted", "discharged", "transferred"].map((status) => ({
                  label: status,
                  value: status,
                })),
              }]}
            />
          )}
        </TabsContent>

        <TabsContent value="beds" className="space-y-4">
          {canManageIpd && (
            <div className="flex justify-end"><BedDialog wards={wards.data ?? []} /></div>
          )}
          {!beds.isPending && beds.data?.length === 0 ? (
            <EmptyState
              icon={BedDouble}
              title="No beds yet"
              description={canManageIpd ? "Add a ward, then add beds to it." : "Ask the front desk to add beds."}
            />
          ) : (
            <DataTable
              columns={bedColumns(setEditingBed, canManageIpd, canViewBilling)}
              data={beds.data ?? []}
              isLoading={beds.isPending}
              searchKey="bedNumber"
              searchPlaceholder="Search beds…"
              facetedFilters={[{
                columnId: "status",
                title: "Status",
                options: ["available", "occupied", "maintenance"].map((status) => ({
                  label: status,
                  value: status,
                })),
              }]}
            />
          )}
        </TabsContent>

        <TabsContent value="wards" className="space-y-4">
          {canManageIpd && (
            <div className="flex justify-end"><WardDialog /></div>
          )}
          {!wards.isPending && wards.data?.length === 0 ? (
            <EmptyState
              icon={Building2}
              title="No wards yet"
              description={canManageIpd ? "Create a ward to start assigning beds." : "Ask the front desk to create wards."}
            />
          ) : (
            <DataTable
              columns={wardColumns(setEditingWard, canManageIpd)}
              data={wards.data ?? []}
              isLoading={wards.isPending}
              searchKey="name"
              searchPlaceholder="Search wards…"
            />
          )}
        </TabsContent>

        <TabsContent value="transfers" className="space-y-4">
          {!transfers.isPending && transfers.data?.length === 0 ? (
            <EmptyState
              icon={ClipboardList}
              title="No transfers"
              description="Bed moves are recorded here with their reason."
            />
          ) : (
            <DataTable
              columns={[
                { accessorKey: "patientName", header: "Patient" },
                {
                  id: "move",
                  header: "Move",
                  accessorFn: (row) => `${row.fromBedNumber} ${row.toBedNumber}`,
                  cell: ({ row }) => `${row.original.fromBedNumber} → ${row.original.toBedNumber}`,
                },
                { accessorKey: "reason", header: "Reason" },
                { accessorKey: "performedBy", header: "By" },
                {
                  accessorKey: "transferredAt",
                  header: "When",
                  cell: ({ row }) => format(new Date(row.getValue<string>("transferredAt")), "dd MMM yyyy, h:mm a"),
                },
              ]}
              data={transfers.data ?? []}
              isLoading={transfers.isPending}
              searchKey="move"
              searchPlaceholder="Search transfers…"
            />
          )}
        </TabsContent>

        {canManageIpd && (
          <TabsContent value="iv-admissions" className="space-y-4">
            <IvPendingPanel canManage={canManageIpd} />
          </TabsContent>
        )}
      </Tabs>

      {editingWard && (
        <WardDialog
          ward={editingWard}
          open
          onOpenChange={(next) => { if (!next) setEditingWard(null); }}
        />
      )}
      {editingBed && (
        <BedDialog
          bed={editingBed}
          wards={wards.data ?? []}
          open
          onOpenChange={(next) => { if (!next) setEditingBed(null); }}
        />
      )}
      {action && (
        <AdmissionActionDialog
          action={action.mode}
          admission={action.admission}
          beds={beds.data ?? []}
          onOpenChange={(next) => { if (!next) setAction(null); }}
        />
      )}
      {recordFor && <AdmissionNursingDialog admission={recordFor} onClose={() => setRecordFor(null)} />}
    </PageContainer>
  );
}
