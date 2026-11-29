import { addDays, format, parseISO } from "date-fns";
import { CalendarDays } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Card } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { ShiftBadge, shiftTimes } from "./components/ShiftBadge";
import { useMyRoster } from "./hooks/useRoster";
import { toIso, weekStart } from "./lib/week";
import type { RosterEntry } from "./schemas/rosterSchema";

const DAYS_AHEAD = 14;

function groupByWeek(days: string[]): [string, string[]][] {
  const groups = new Map<string, string[]>();
  for (const day of days) {
    const key = toIso(weekStart(parseISO(day)));
    groups.set(key, [...(groups.get(key) ?? []), day]);
  }
  return [...groups.entries()];
}

function DayRow({ day, isToday, entry }: { day: string; isToday: boolean; entry?: RosterEntry }) {
  return (
    <div className={cn("flex items-center gap-3 px-4 py-3", isToday && "bg-muted/40")}>
      <div className="w-24 shrink-0">
        <div className="text-sm font-medium">{isToday ? "Today" : format(parseISO(day), "EEEE")}</div>
        <div className="text-xs text-muted-foreground tabular">{format(parseISO(day), "d MMM")}</div>
      </div>
      {entry ? (
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <ShiftBadge shift={entry.shiftType} />
            {entry.shiftType === "off" ? (
              <span className="text-sm text-muted-foreground">Day off</span>
            ) : (
              <span className="text-sm tabular">{shiftTimes(entry.startTime, entry.endTime)}</span>
            )}
          </div>
          {entry.notes && <p className="mt-1 truncate text-xs text-muted-foreground">{entry.notes}</p>}
        </div>
      ) : (
        <span className="text-sm text-muted-foreground">Not assigned</span>
      )}
    </div>
  );
}

/** `/my-roster` (every role): the signed-in person's next 14 days. */
export default function MyRosterPage() {
  const now = new Date();
  const days = Array.from({ length: DAYS_AHEAD }, (_, i) => toIso(addDays(now, i)));
  const roster = useMyRoster(days[0], days[DAYS_AHEAD - 1]);
  const byDate = new Map((roster.data ?? []).map((entry) => [entry.rosterDate, entry]));

  return (
    <PageContainer max="narrow">
      <PageHeader title="My Roster" description="Your shifts for the next two weeks." />
      {roster.isError ? (
        <p className="text-sm text-destructive">Could not load your roster: {roster.error.message}</p>
      ) : roster.isPending ? (
        <div className="space-y-2">
          {Array.from({ length: 5 }, (_, i) => (
            <Skeleton key={i} className="h-14 w-full" />
          ))}
        </div>
      ) : roster.data.length === 0 ? (
        <EmptyState
          icon={CalendarDays}
          title="No roster assigned yet"
          description="No roster assigned yet — check with reception."
        />
      ) : (
        <div className="space-y-6">
          {groupByWeek(days).map(([week, inWeek]) => (
            <section key={week} className="space-y-2">
              <h2 className="text-sm font-medium text-muted-foreground">
                Week of {format(parseISO(week), "d MMMM")}
              </h2>
              <Card className="gap-0 divide-y py-0">
                {inWeek.map((day) => (
                  <DayRow key={day} day={day} isToday={day === days[0]} entry={byDate.get(day)} />
                ))}
              </Card>
            </section>
          ))}
        </div>
      )}
    </PageContainer>
  );
}
