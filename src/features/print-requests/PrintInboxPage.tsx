import { useSearchParams } from "react-router-dom";
import { Printer, RotateCw } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Highlight } from "./components/Highlight";
import { LabReportsSection } from "./components/LabReportsSection";
import { PrescriptionsReadySection } from "./components/PrescriptionsReadySection";
import { PrintInboxRow } from "./components/PrintInboxRow";
import {
  useDesktopPrintAvailable,
  useDirectPrintRequest,
  useOpenPrintRequest,
  usePrintInbox,
  useSavePrintRequest,
} from "./hooks/usePrintRequests";
import { PageContainer } from "@/shared/components/layout/PageContainer";

/** Everything clinical staff released for reception, including reprints. */
export default function PrintInboxPage() {
  const inbox = usePrintInbox();
  const [params] = useSearchParams();
  const highlight = Number(params.get("visit")) || null;
  const open = useOpenPrintRequest();
  const save = useSavePrintRequest();
  const direct = useDirectPrintRequest();
  const desktopPrint = useDesktopPrintAvailable();
  const busy = open.isPending || save.isPending || direct.isPending;

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Ready to Print"
        description="Finished prescriptions and lab reports, and documents clinical staff released for printing."
        action={
          <Button size="sm" variant="outline" onClick={() => inbox.refetch()} disabled={inbox.isFetching}>
            <RotateCw /> Refresh
          </Button>
        }
      />

      <PrescriptionsReadySection highlightVisitId={highlight} />
      <LabReportsSection inbox={inbox.data ?? []} highlightVisitId={highlight} />

      {inbox.isPending ? (
        <div className="flex flex-col gap-3">
          <Skeleton className="h-20 rounded-xl" />
          <Skeleton className="h-20 rounded-xl" />
          <Skeleton className="h-20 rounded-xl" />
        </div>
      ) : inbox.isError ? (
        <p className="text-sm text-destructive">Could not load the print inbox: {inbox.error.message}</p>
      ) : inbox.data.length === 0 ? (
        <EmptyState
          icon={Printer}
          title="Nothing to print"
          description="Doctors and lab staff can send documents here. They appear automatically."
        />
      ) : (
        <div className="flex flex-col gap-3">
          {inbox.data.map((request) => (
            <Highlight key={request.id} on={request.visitId === highlight}>
              <PrintInboxRow
                request={request}
                onOpen={() => open.mutate(request)}
                onSave={() => save.mutate(request)}
                onDirectPrint={() => direct.mutate(request)}
                canDirectPrint={desktopPrint.data === true}
                busy={busy}
              />
            </Highlight>
          ))}
        </div>
      )}
    </PageContainer>
  );
}
