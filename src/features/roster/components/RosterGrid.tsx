import { format, parseISO } from "date-fns";
import { Plus, UserX } from "lucide-react";

import { Skeleton } from "@/shared/components/ui/skeleton";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/shared/components/ui/table";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/shared/components/ui/tooltip";
import { cn } from "@/shared/lib/utils";
import type { StaffRoster } from "../schemas/rosterSchema";
import type { RosterCell } from "./RosterCellDialog";
import { ShiftBadge, shiftTimes } from "./ShiftBadge";

/** 7 day columns × staff rows. Clicking a cell opens the editor. */
export function RosterGrid({
  days,
  today,
  staff,
  isLoading,
  onEdit,
}: {
  days: string[];
  today: string;
  staff: StaffRoster[];
  isLoading: boolean;
  onEdit: (cell: RosterCell) => void;
}) {
  return (
    <div className="overflow-x-auto rounded-xl border bg-card shadow-card">
      <Table className="min-w-[56rem] table-fixed">
        <TableHeader>
          <TableRow>
            <TableHead className="sticky left-0 z-10 w-44 bg-card">Staff</TableHead>
            {days.map((day) => (
              <TableHead key={day} className={cn("text-center", day === today && "text-foreground")}>
                <div className="text-xs uppercase">{format(parseISO(day), "EEE")}</div>
                <div className={cn("tabular", day === today && "font-semibold")}>{format(parseISO(day), "d MMM")}</div>
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {isLoading
            ? Array.from({ length: 4 }, (_, i) => (
                <TableRow key={i}>
                  <TableCell colSpan={8}><Skeleton className="h-10 w-full" /></TableCell>
                </TableRow>
              ))
            : staff.map((person) => {
                const byDate = new Map(person.entries.map((entry) => [entry.rosterDate, entry]));
                return (
                  <TableRow key={person.staffId}>
                    <TableCell className="sticky left-0 z-10 bg-card">
                      <div className="flex items-center gap-1.5 truncate font-medium">
                        {person.staffName}
                        {!person.hasAccount && (
                          <Tooltip>
                            <TooltipTrigger asChild>
                              <UserX className="size-3.5 shrink-0 text-muted-foreground" aria-label="No user account" />
                            </TooltipTrigger>
                            <TooltipContent>No linked user account — will not be notified</TooltipContent>
                          </Tooltip>
                        )}
                      </div>
                      <div className="text-xs capitalize text-muted-foreground">{person.staffRole}</div>
                    </TableCell>
                    {days.map((day) => {
                      const entry = byDate.get(day) ?? null;
                      return (
                        <TableCell key={day} className={cn("p-1", day === today && "bg-muted/40")}>
                          <button
                            type="button"
                            onClick={() =>
                              onEdit({ staffId: person.staffId, staffName: person.staffName, hasAccount: person.hasAccount, date: day, entry })
                            }
                            className="flex h-14 w-full flex-col items-center justify-center gap-1 rounded-md text-xs transition-colors hover:bg-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                            aria-label={`${person.staffName}, ${day}: ${entry ? entry.shiftType : "unassigned"}`}
                          >
                            {entry ? (
                              <>
                                <ShiftBadge shift={entry.shiftType} />
                                <span className="tabular text-muted-foreground">{shiftTimes(entry.startTime, entry.endTime)}</span>
                              </>
                            ) : (
                              <Plus className="size-4 text-muted-foreground/50" />
                            )}
                          </button>
                        </TableCell>
                      );
                    })}
                  </TableRow>
                );
              })}
        </TableBody>
      </Table>
    </div>
  );
}
