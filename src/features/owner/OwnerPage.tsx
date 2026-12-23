import { Clock, Droplets, FlaskConical, Printer } from "lucide-react";

import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { TrolleyStatusCard } from "@/features/pharmacy/trolley/components/TrolleyStatusCard";
import { DoctorTokensCard } from "./components/DoctorTokensCard";
import { StatCard } from "@/shared/components/layout/StatCard";
import { useOwnerOps } from "./hooks/useOwnerOps";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function OwnerPage() {
  const ops = useOwnerOps();

  return (
    <PageContainer max="full">
      <PageHeader title="Owner ops" description="Live view of the hospital floor. Refreshes every 15 seconds." />
      {ops.isPending ? (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
          {Array.from({ length: 4 }, (_, i) => (
            <Skeleton key={i} className="h-24" />
          ))}
        </div>
      ) : ops.isError ? (
        <p className="text-sm text-destructive">Could not load the ops board: {ops.error.message}</p>
      ) : (
        <>
          <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
            <StatCard
              icon={Clock}
              label="Shift"
              valueClassName="capitalize"
              value={ops.data.shift ? ops.data.shift.shiftType : "Closed"}
              hint={
                ops.data.shift
                  ? `Opened ${ops.data.shift.openedAt}${ops.data.shift.openedBy ? ` by ${ops.data.shift.openedBy}` : ""}`
                  : `Business date ${ops.data.businessDate}`
              }
            />
            <StatCard icon={FlaskConical} label="Lab orders pending" value={ops.data.labPending} />
            <StatCard icon={Printer} label="Prints awaiting approval" value={ops.data.printPending} />
            <StatCard icon={Droplets} label="IV drips running" value={ops.data.ivRunning} hint="Tracking arrives with IV module" />
          </div>
          <TrolleyStatusCard />
          <DoctorTokensCard doctors={ops.data.doctors} />
        </>
      )}
    </PageContainer>
  );
}
