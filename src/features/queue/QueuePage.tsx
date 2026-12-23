import { MonitorPlay, Ticket } from "lucide-react";
import { Link } from "react-router-dom";
import { toast } from "sonner";

import { AttendanceQrCard } from "@/features/attendance/components/qr/AttendanceQrCard";
import { OverrideRequestsCard } from "@/features/attendance/components/qr/OverrideRequestsCard";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { HomeSummary } from "@/features/home/components/HomeSummary";
import { OutstandingPatientsCard } from "@/features/patient-billing/components/OutstandingPatientsCard";
import { ScheduleHomeVisitDialog } from "@/features/home-visits/components/ScheduleHomeVisitDialog";
import { CashierCard } from "@/features/shifts/components/CashierCard";
import { NewVisitDialog } from "@/features/visits/components/NewVisitDialog";
import { WalkinLabDialog } from "@/features/walkin-lab/components/WalkinLabDialog";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { CancelTokenDialog } from "./components/CancelTokenDialog";
import { QueueBoard } from "./components/QueueBoard";
import { QueueBoardSkeleton } from "./components/QueueBoardSkeleton";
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

      {user && <HomeSummary user={user} />}

      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
        <section aria-label="Token board" className="space-y-4">
          <div className="flex flex-wrap items-end justify-between gap-x-6 gap-y-2">
            <QueueFilters
              businessDate={businessDate}
              doctorId={null}
              doctors={[]}
              onBusinessDateChange={setBusinessDate}
              onDoctorChange={() => undefined}
              hideDoctor
            />
            <p className="flex flex-wrap items-center gap-x-3 text-xs text-muted-foreground">
              <span>Updates every 5 seconds · right-click a token for actions</span>
              <Button variant="link" size="xs" className="px-0" asChild>
                <Link to="/queue-display" target="_blank" rel="noopener noreferrer">
                  Open public display
                </Link>
              </Button>
            </p>
          </div>
          {groups.isError ? (
            <EmptyState icon={Ticket} title="Could not load the queue" description={groups.error.message} />
          ) : groups.isPending ? (
            <QueueBoardSkeleton className="grid gap-4 lg:grid-cols-2" />
          ) : (
            <QueueBoard
              groups={groups.data ?? []}
              role={user?.role}
              busyId={actions.busyId}
              onAction={actions.run}
            />
          )}
        </section>

        <aside className="space-y-4">
          <CashierCard />
          {user?.role === "admin" && <OverrideRequestsCard />}
          <OutstandingPatientsCard businessDate={businessDate} />
          <AttendanceQrCard />
        </aside>
      </div>

      <CancelTokenDialog
        token={actions.cancelling}
        pending={actions.pending}
        onConfirm={actions.confirmCancel}
        onClose={actions.clearCancel}
      />
    </PageContainer>
  );
}
