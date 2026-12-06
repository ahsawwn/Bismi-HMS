import { useState } from "react";

import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { toIsoDate } from "@/shared/components/ui/date-picker";
import { ActiveShiftsSection } from "./components/oversight/ActiveShiftsSection";
import { RecentShiftsSection } from "./components/oversight/RecentShiftsSection";
import { ShiftSummaryCards } from "./components/oversight/ShiftSummaryCards";
import { useActiveShifts, useShiftsRange } from "./hooks/useShiftOversight";

/** `/shifts` (admin): who is on duty now, force actions, and shift history. */
export default function ShiftsPage() {
  const todayIso = toIsoDate(new Date());
  const [from, setFrom] = useState(todayIso);
  const [to, setTo] = useState(todayIso);
  const active = useActiveShifts();
  const today = useShiftsRange({ fromDate: todayIso, toDate: todayIso });

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Shifts"
        description="Every open shift, today's openings and closes, and admin overrides. Force actions need no OTP and are audited under your name."
      />
      <div className="space-y-8">
        <ShiftSummaryCards
          active={active.data ?? []}
          today={today.data ?? []}
          isLoading={active.isPending || today.isPending}
        />
        {active.isError ? (
          <p className="text-sm text-destructive">Could not load open shifts: {active.error.message}</p>
        ) : (
          <ActiveShiftsSection
            rows={active.data ?? []}
            isLoading={active.isPending}
            fetchedAt={active.dataUpdatedAt}
          />
        )}
        <RecentShiftsSection from={from} to={to} onFrom={setFrom} onTo={setTo} />
      </div>
    </PageContainer>
  );
}
