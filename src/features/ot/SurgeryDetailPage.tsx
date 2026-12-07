import { ArrowLeft, Lock } from "lucide-react";
import { Link, useParams } from "react-router-dom";

import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { BillingCard } from "./components/detail/BillingCard";
import { ChecklistCard } from "./components/detail/ChecklistCard";
import { ConsumablesCard } from "./components/detail/ConsumablesCard";
import { OperativeNotesCard } from "./components/detail/OperativeNotesCard";
import { OverviewCard } from "./components/detail/OverviewCard";
import { RoundsCard } from "./components/detail/RoundsCard";
import { SurgeryActions } from "./components/detail/SurgeryActions";
import { SurgeryBloodCard } from "./components/detail/SurgeryBloodCard";
import { SurgeryStatusBadge } from "./components/SurgeryStatusBadge";
import { useSurgery } from "./hooks/useOt";
import { localStamp } from "./lib/ot";

/** One surgery: overview, pre-op, WHO checklist, intra-op, consumables, post-op, blood, billing. */
export default function SurgeryDetailPage() {
  const id = Number(useParams().id);
  const query = useSurgery(id);

  if (query.isPending) return <PageContainer><Skeleton className="h-96 w-full" /></PageContainer>;
  if (query.isError) return <PageContainer><p className="text-sm text-destructive">{query.error.message}</p></PageContainer>;
  const detail = query.data;
  const { surgery } = detail;

  return (
    <PageContainer max="wide">
      <Button variant="ghost" size="sm" asChild className="-ml-2 w-fit">
        <Link to="/ot"><ArrowLeft /> Surgery / OT</Link>
      </Button>
      <PageHeader
        title={`${surgery.procedureName} — ${surgery.patientName}`}
        description={`Surgery #${surgery.id} · ${surgery.otRoomName} · ${surgery.scheduledDate} ${surgery.scheduledStart ?? ""}`}
        action={<SurgeryStatusBadge surgery={surgery} />}
      />
      <SurgeryActions surgery={surgery} />
      {surgery.surgeonSignatureAt && (
        <Alert>
          <Lock />
          <AlertTitle>Signed and locked</AlertTitle>
          <AlertDescription>
            Signed by {surgery.surgeonSignatureByName} on {localStamp(surgery.surgeonSignatureAt)}. Edits need the surgeon
            or an admin to reopen it (audited) and sign again. Post-op rounds continue.
          </AlertDescription>
        </Alert>
      )}
      {surgery.status === "cancelled" && (
        <Alert variant="destructive"><AlertTitle>Cancelled</AlertTitle><AlertDescription>{surgery.statusReason}</AlertDescription></Alert>
      )}
      <div className="grid gap-6 xl:grid-cols-2">
        <OverviewCard surgery={surgery} />
        <ChecklistCard detail={detail} />
      </div>
      <OperativeNotesCard surgery={surgery} />
      <div className="grid gap-6 xl:grid-cols-2">
        <ConsumablesCard detail={detail} />
        <RoundsCard rounds={detail.rounds} />
      </div>
      <div className="grid gap-6 xl:grid-cols-2">
        <SurgeryBloodCard requests={detail.bloodRequests} />
        <BillingCard detail={detail} />
      </div>
    </PageContainer>
  );
}
