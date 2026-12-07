import { useMemo, useState } from "react";
import { ChevronLeft, ChevronRight } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useOtRooms, useSurgeries } from "../hooks/useOt";
import { useOtAccess } from "../hooks/useOtAccess";
import { useReschedule } from "../hooks/useOtMutations";
import { clock, isEditable, minutesOf, STATUS_CLASS } from "../lib/ot";
import type { Surgery } from "../schemas/otSchema";

const DAY_START = 6 * 60;
const DAY_END = 22 * 60;
const PX_PER_MIN = 0.5;
const iso = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;

function weekFrom(offset: number): string[] {
  const monday = new Date();
  monday.setDate(monday.getDate() - ((monday.getDay() + 6) % 7) + offset * 7);
  return Array.from({ length: 7 }, (_, i) => iso(new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i)));
}

/** Week grid (rooms × days). Drag a block to another day, time or room to reschedule. */
export function OtCalendarTab() {
  const navigate = useNavigate();
  const access = useOtAccess();
  const [offset, setOffset] = useState(0);
  const days = useMemo(() => weekFrom(offset), [offset]);
  const rooms = useOtRooms().data ?? [];
  const surgeries = useSurgeries({ from: days[0], to: days[6] });
  const reschedule = useReschedule();
  const [dragging, setDragging] = useState<Surgery | null>(null);

  function drop(event: React.DragEvent<HTMLDivElement>, date: string, roomId: number) {
    event.preventDefault();
    if (!dragging) return;
    const top = event.clientY - event.currentTarget.getBoundingClientRect().top;
    const start = Math.round((DAY_START + top / PX_PER_MIN) / 15) * 15;
    reschedule.mutate({ id: dragging.id, date, start: clock(Math.min(start, 23 * 60 + 45)), roomId });
    setDragging(null);
  }

  return (
    <div className="space-y-3">
      <div className="flex items-center gap-2">
        <Button size="icon" variant="outline" aria-label="Previous week" onClick={() => setOffset((o) => o - 1)}><ChevronLeft /></Button>
        <Button variant="outline" onClick={() => setOffset(0)}>This week</Button>
        <Button size="icon" variant="outline" aria-label="Next week" onClick={() => setOffset((o) => o + 1)}><ChevronRight /></Button>
        <span className="tabular text-sm text-muted-foreground">{days[0]} – {days[6]} · {clock(DAY_START)}–{clock(DAY_END)}</span>
      </div>
      {surgeries.isPending && <Skeleton className="h-96 w-full" />}
      {surgeries.isError && <p className="text-sm text-destructive">{surgeries.error.message}</p>}
      {surgeries.data && rooms.map((room) => (
        <div key={room.id} className="rounded-md border">
          <p className="border-b px-3 py-2 text-sm font-medium">{room.name}</p>
          <div className="grid grid-cols-7 divide-x overflow-x-auto">
            {days.map((date) => (
              <div key={date} className="min-w-28">
                <p className="tabular border-b px-2 py-1 text-xs text-muted-foreground">
                  {new Date(`${date}T00:00`).toLocaleDateString([], { weekday: "short", day: "numeric", month: "short" })}
                </p>
                <div className="relative bg-muted/20" style={{ height: (DAY_END - DAY_START) * PX_PER_MIN }}
                  onDragOver={(event) => dragging && event.preventDefault()} onDrop={(event) => drop(event, date, room.id)}>
                  {surgeries.data.filter((s) => s.otRoomId === room.id && s.scheduledDate === date && s.status !== "cancelled")
                    .map((surgery) => {
                      const start = minutesOf(surgery.scheduledStart) ?? DAY_START;
                      const top = Math.max(0, (start - DAY_START) * PX_PER_MIN);
                      const draggable = access.canSchedule && isEditable(surgery);
                      return (
                        <button key={surgery.id} type="button" draggable={draggable}
                          onDragStart={() => setDragging(surgery)} onDragEnd={() => setDragging(null)}
                          onClick={() => void navigate(`/ot/surgery/${surgery.id}`)}
                          className={cn("absolute inset-x-1 overflow-hidden rounded px-1 text-left text-xs shadow-sm",
                            STATUS_CLASS[surgery.status], draggable && "cursor-grab")}
                          style={{ top, height: Math.max(18, surgery.scheduledDurationMinutes * PX_PER_MIN) }}
                          title={`${surgery.scheduledStart} ${surgery.patientName} — ${surgery.procedureName}`}>
                          <span className="tabular">{surgery.scheduledStart}</span> {surgery.patientName}
                          <span className="block truncate">{surgery.procedureName}</span>
                        </button>
                      );
                    })}
                </div>
              </div>
            ))}
          </div>
        </div>
      ))}
      {surgeries.data && rooms.length === 0 && <p className="text-sm text-muted-foreground">No OT rooms yet. An admin adds them in the OT rooms tab.</p>}
    </div>
  );
}
