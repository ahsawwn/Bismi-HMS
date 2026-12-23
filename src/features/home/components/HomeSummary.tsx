import { CheckCircle2, CircleDollarSign, Clock4, FlaskConical, Hourglass, Pill, Stethoscope, Wallet } from "lucide-react";

import { canUserAccess } from "@/features/auth/lib/roles";
import type { SessionUser } from "@/features/auth/schemas/authSchema";
import { useDashboardSummary } from "@/features/dashboard/hooks/useDashboard";
import { useLabOrders } from "@/features/labs/hooks/useLabs";
import { useOutstandingPatients } from "@/features/patient-billing/hooks/usePatientBilling";
import { outstandingTone } from "@/features/patient-billing/lib/billing";
import { usePharmacyLowStock } from "@/features/pharmacy/hooks/usePharmacy";
import { useQueue } from "@/features/queue/hooks/useQueue";
import { useQueueBusinessDate } from "@/features/queue/hooks/useQueueBusinessDate";
import { useCurrentShift, useShiftDefinitions } from "@/features/shifts/hooks/useShifts";
import { StatCard } from "@/shared/components/layout/StatCard";
import { formatMoney } from "@/shared/lib/utils";

const NONE = "—";

function ShiftCard() {
  const shift = useCurrentShift();
  const definitions = useShiftDefinitions();
  const current = shift.data;
  const label = definitions.data?.find((item) => item.code === current?.shiftType)?.label ?? current?.shiftType;
  return (
    <StatCard
      icon={Clock4}
      label="Current shift"
      value={current ? label : "Not open"}
      hint={current ? `${current.status === "paused" ? "Paused · " : ""}${current.businessDate}` : "Open a shift to take money"}
      loading={shift.isPending}
    />
  );
}

function FinanceCards() {
  const summary = useDashboardSummary();
  const [businessDate] = useQueueBusinessDate();
  const outstanding = useOutstandingPatients(businessDate);
  const total = outstanding.data?.reduce((sum, row) => sum + row.outstandingPaise, 0);
  const today = summary.data?.today;
  return (
    <>
      <StatCard icon={CircleDollarSign} label="Today's revenue" value={today ? formatMoney(today.revenuePaise) : NONE} loading={summary.isPending} to="/dashboard" />
      <StatCard icon={Stethoscope} label="Visits today" value={today?.visits ?? NONE} hint={today && `${today.completedVisits} completed`} loading={summary.isPending} />
      <StatCard
        icon={Wallet}
        label="Outstanding today"
        value={total === undefined ? NONE : formatMoney(total)}
        valueClassName={total === undefined ? undefined : outstandingTone(total)}
        hint={outstanding.data && `${outstanding.data.length} patient${outstanding.data.length === 1 ? "" : "s"}`}
        loading={outstanding.isPending}
      />
    </>
  );
}

function DoctorCards({ doctorId }: { doctorId: number | null }) {
  const [businessDate] = useQueueBusinessDate();
  const queue = useQueue({ businessDate, doctorId }, doctorId !== null);
  const count = (status: string) => queue.data?.filter((token) => token.status === status).length ?? NONE;
  return (
    <>
      <StatCard icon={Hourglass} label="Patients waiting" value={count("waiting")} loading={queue.isLoading} to="/doctor/queue" />
      <StatCard icon={CheckCircle2} label="Seen today" value={count("done")} loading={queue.isLoading} />
    </>
  );
}

function LabCards() {
  const orders = useLabOrders();
  const count = (status: string) => orders.data?.filter((order) => order.status === status).length ?? NONE;
  return (
    <>
      <StatCard icon={FlaskConical} label="Lab orders waiting" value={count("ordered")} loading={orders.isPending} to="/labs" />
      <StatCard icon={Hourglass} label="Lab orders in progress" value={count("in_progress")} loading={orders.isPending} to="/labs" />
    </>
  );
}

function PharmacyCard() {
  const lowStock = usePharmacyLowStock();
  return <StatCard icon={Pill} label="Low-stock items" value={lowStock.data ?? NONE} loading={lowStock.isPending} to="/pharmacy" />;
}

/** Money appears only for users who may open the dashboard; clinical roles get counts. */
export function HomeSummary({ user }: { user: SessionUser }) {
  return (
    <section aria-label="Today's summary" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <ShiftCard />
      {canUserAccess(user, "/dashboard") && <FinanceCards />}
      {user.role === "doctor" && canUserAccess(user, "/doctor/queue") && <DoctorCards doctorId={user.doctorId} />}
      {user.role === "lab" && canUserAccess(user, "/labs") && <LabCards />}
      {user.role === "pharmacy" && canUserAccess(user, "/pharmacy") && <PharmacyCard />}
    </section>
  );
}
