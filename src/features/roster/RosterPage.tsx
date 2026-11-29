import { useState } from "react";
import { addDays, format } from "date-fns";
import { CalendarDays, ChevronLeft, ChevronRight, Users } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { useAuth } from "@/features/auth/providers/AuthProvider";
import { BulkAssignDialog } from "./components/BulkAssignDialog";
import { RosterCellDialog, type RosterCell } from "./components/RosterCellDialog";
import { RosterGrid } from "./components/RosterGrid";
import { useRosterRange } from "./hooks/useRoster";
import { toIso, weekDays, weekStart } from "./lib/week";

/** `/roster` (admin, reception): the weekly duty grid. */
export default function RosterPage() {
  const { user } = useAuth();
  const [start, setStart] = useState(() => weekStart(new Date()));
  const [cell, setCell] = useState<RosterCell | null>(null);
  const [bulkOpen, setBulkOpen] = useState(false);
  const days = weekDays(start);
  const from = days[0];
  const to = days[6];
  const roster = useRosterRange(from, to);
  const today = toIso(new Date());

  return (
    <PageContainer max="full">
      <PageHeader
        title="Duty Roster"
        description="Assign weekly shifts. Staff with a linked account are notified the morning before."
        action={
          <Button size="sm" onClick={() => setBulkOpen(true)} disabled={!roster.data?.length}>
            <Users /> Bulk assign
          </Button>
        }
      />
      <div className="mb-4 flex flex-wrap items-center gap-2">
        <Button size="icon" variant="outline" aria-label="Previous week" onClick={() => setStart(addDays(start, -7))}>
          <ChevronLeft />
        </Button>
        <Button size="sm" variant="outline" onClick={() => setStart(weekStart(new Date()))}>
          Today
        </Button>
        <Button size="icon" variant="outline" aria-label="Next week" onClick={() => setStart(addDays(start, 7))}>
          <ChevronRight />
        </Button>
        <span className="ml-1 text-sm font-medium tabular">
          {format(start, "d MMM")} – {format(addDays(start, 6), "d MMM yyyy")}
        </span>
      </div>
      {roster.isError ? (
        <p className="text-sm text-destructive">Could not load the roster: {roster.error.message}</p>
      ) : !roster.isPending && roster.data.length === 0 ? (
        <EmptyState
          icon={CalendarDays}
          title="No active staff"
          description="Add staff in Settings → Staff, then assign their shifts here."
        />
      ) : (
        <RosterGrid
          days={days}
          today={today}
          staff={roster.data ?? []}
          isLoading={roster.isPending}
          onEdit={setCell}
        />
      )}
      {cell && (
        <RosterCellDialog cell={cell} canDelete={user?.role === "admin"} onClose={() => setCell(null)} />
      )}
      {bulkOpen && roster.data && (
        <BulkAssignDialog staff={roster.data} from={from} to={to} onClose={() => setBulkOpen(false)} />
      )}
    </PageContainer>
  );
}
