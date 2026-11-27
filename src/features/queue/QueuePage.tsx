import { useMemo, useState } from "react";
import { format } from "date-fns";
import { MonitorPlay, Ticket } from "lucide-react";
import { Link } from "react-router-dom";
import { toast } from "sonner";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { canAccess, QUEUE_ROLES } from "@/features/auth/lib/roles";
import { useDoctors } from "@/features/doctors/hooks/useDoctors";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { IssueTokenDialog } from "./components/IssueTokenDialog";
import { QueueFilters } from "./components/QueueFilters";
import { QueueTable } from "./components/QueueTable";
import { openQueueDisplayWindow } from "./lib/openQueueDisplay";
import { useQueue, useSetTokenStatus } from "./hooks/useQueue";
import type { TokenStatus, VisitToken } from "./schemas/queueSchema";

export default function QueuePage() {
  const { user } = useAuth();
  const doctors = useDoctors();
  const [businessDate, setBusinessDate] = useState(() => format(new Date(), "yyyy-MM-dd"));
  const [doctorId, setDoctorId] = useState<number | null>(null);
  const [busyId, setBusyId] = useState<number | null>(null);
  const setStatus = useSetTokenStatus();
  const canManage = canAccess(user?.role, QUEUE_ROLES);
  const filter = useMemo(() => ({ businessDate, doctorId }), [businessDate, doctorId]);
  const queue = useQueue(filter);

  function changeStatus(token: VisitToken, status: Extract<TokenStatus, "skipped" | "cancelled">) {
    setBusyId(token.id);
    setStatus.mutate(
      { id: token.id, status },
      {
        onSuccess: (updated) => toast.success(`${updated.tokenLabel} ${status}`),
        onError: (error) => toast.error(error.message),
        onSettled: () => setBusyId(null),
      },
    );
  }

  async function openDisplay() {
    try {
      await openQueueDisplayWindow();
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the queue display");
    }
  }

  return (
    <div className="space-y-6">
      <PageHeader
        title="Queue"
        description="Issue tokens and manage patient flow at the reception desk."
        action={
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="outline" onClick={openDisplay}>
              <MonitorPlay /> Open display window
            </Button>
            <IssueTokenDialog businessDate={businessDate} defaultDoctorId={doctorId} />
          </div>
        }
      />

      <Card>
        <CardContent className="space-y-4 pt-5">
          <QueueFilters
            businessDate={businessDate}
            doctorId={doctorId}
            doctors={doctors.data ?? []}
            onBusinessDateChange={setBusinessDate}
            onDoctorChange={setDoctorId}
          />
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm text-muted-foreground">
            <span>{queue.data?.length ?? 0} tokens</span>
            <Button variant="link" size="xs" asChild>
              <Link to="/queue-display" target="_blank" rel="noopener noreferrer">
                Open public display
              </Link>
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card className="overflow-hidden p-0">
        {queue.isError ? (
          <EmptyState
            icon={Ticket}
            title="Could not load the queue"
            description={queue.error.message}
            className="m-5"
          />
        ) : queue.isPending ? (
          <p className="p-6 text-sm text-muted-foreground">Loading queue…</p>
        ) : (
          <QueueTable
            tokens={queue.data ?? []}
            canManage={canManage}
            busyId={busyId}
            onSkip={(token) => changeStatus(token, "skipped")}
            onCancel={(token) => changeStatus(token, "cancelled")}
          />
        )}
      </Card>
    </div>
  );
}
