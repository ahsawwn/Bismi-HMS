import { MonitorPlay, Ticket } from "lucide-react";
import { Link } from "react-router-dom";
import { toast } from "sonner";

import { AttendanceQrCard } from "@/features/attendance/components/qr/AttendanceQrCard";
import { OverrideRequestsCard } from "@/features/attendance/components/qr/OverrideRequestsCard";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { OutstandingPatientsCard } from "@/features/patient-billing/components/OutstandingPatientsCard";
import { ScheduleHomeVisitDialog } from "@/features/home-visits/components/ScheduleHomeVisitDialog";
import { CashierCard } from "@/features/shifts/components/CashierCard";
import { NewVisitDialog } from "@/features/visits/components/NewVisitDialog";
import { WalkinLabDialog } from "@/features/walkin-lab/components/WalkinLabDialog";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { CancelTokenDialog } from "./components/CancelTokenDialog";
import { QueueBoard } from "./components/QueueBoard";
import { QueueFilters } from "./components/QueueFilters";
import { openQueueDisplayWindow } from "./lib/openQueueDisplay";
import { useQueueActions } from "./hooks/useQueueActions";
import { useQueueBusinessDate } from "./hooks/useQueueBusinessDate";
import { useQueueGroups } from "./hooks/useQueue";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function QueuePage() {
  const { user } = useAuth();
  const [businessDate, setBusinessDate] = useQueueBusinessDate();
  const groups = useQueueGroups(businessDate);
  const actions = useQueueActions();

  async function openDisplay() {
    try {
      await openQueueDisplayWindow();
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Could not open the queue display");
    }
  }

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Queue"
        description="Register patients and manage the live token board."
        action={
          <div className="flex flex-wrap items-center gap-2">
            <Button size="sm" variant="outline" onClick={() => void openDisplay()}>
              <MonitorPlay /> Open display window
            </Button>
            <WalkinLabDialog />
            <ScheduleHomeVisitDialog />
            <NewVisitDialog />
          </div>
        }
      />

      <CashierCard />
      {user?.role === "admin" && <OverrideRequestsCard />}
      <OutstandingPatientsCard businessDate={businessDate} />
      <AttendanceQrCard />

      <Card>
        <CardContent className="space-y-4 pt-5">
          <QueueFilters
            businessDate={businessDate}
            doctorId={null}
            doctors={[]}
            onBusinessDateChange={setBusinessDate}
            onDoctorChange={() => undefined}
            hideDoctor
          />
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-sm text-muted-foreground">
            <span>Updates every 5 seconds</span>
            <Button variant="link" size="xs" asChild>
              <Link to="/queue-display" target="_blank" rel="noopener noreferrer">
                Open public display
              </Link>
            </Button>
          </div>
        </CardContent>
      </Card>

      <Card className="overflow-hidden p-0">
        {groups.isError ? (
          <EmptyState
            icon={Ticket}
            title="Could not load the queue"
            description={groups.error.message}
            className="m-5"
          />
        ) : groups.isPending ? (
          <p className="p-6 text-sm text-muted-foreground">Loading queue…</p>
        ) : (
          <QueueBoard
            groups={groups.data ?? []}
            role={user?.role}
            busyId={actions.busyId}
            onAction={actions.run}
          />
        )}
      </Card>

      <CancelTokenDialog
        token={actions.cancelling}
        pending={actions.pending}
        onConfirm={actions.confirmCancel}
        onClose={actions.clearCancel}
      />
    </PageContainer>
  );
}
