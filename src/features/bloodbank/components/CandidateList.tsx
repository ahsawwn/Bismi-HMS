import { Checkbox } from "@/shared/components/ui/checkbox";
import { formatDisplayDate } from "@/shared/components/ui/date-picker";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { cn } from "@/shared/lib/utils";
import { expiryText, expiryTone } from "../lib/bloodbank";
import { RESULTS, type UnitCandidate } from "../schemas/bloodbankSchema";

export type Picks = Record<number, (typeof RESULTS)[number]>;

/** Available units with the server's live verdict; incompatible ones cannot be ticked. */
export function CandidateList({ candidates, picks, onChange, limit, groupKnown }: {
  candidates: UnitCandidate[]; picks: Picks; onChange: (picks: Picks) => void; limit: number; groupKnown: boolean;
}) {
  if (candidates.length === 0) {
    return <p className="text-sm text-muted-foreground">No available, in-date units of this component.</p>;
  }
  const compatibleCount = Object.values(picks).filter((result) => result === "compatible").length;
  const toggle = (unitId: number, on: boolean) => {
    const next = { ...picks };
    if (on) next[unitId] = "compatible";
    else delete next[unitId];
    onChange(next);
  };

  return (
    <ul className="max-h-80 divide-y overflow-y-auto rounded-md border text-sm">
      {candidates.map(({ unit, compatible, reason }) => {
        const picked = unit.id in picks;
        const full = !picked && compatibleCount >= limit;
        return (
          <li key={unit.id} className={cn("flex flex-wrap items-center gap-3 px-3 py-2", !compatible && "bg-muted/40")}>
            <Checkbox checked={picked} disabled={!compatible || full} aria-label={`Select bag ${unit.bagNumber}`}
              onCheckedChange={(value) => toggle(unit.id, value === true)} />
            <span className="w-28 font-medium">Bag {unit.bagNumber}</span>
            <span className="w-10 font-semibold">{unit.bloodGroup}</span>
            <span className="tabular">{formatDisplayDate(unit.expiryOn)}</span>
            <span className={cn("tabular text-xs", expiryTone(unit.daysToExpiry, 7))}>{expiryText(unit.daysToExpiry)}</span>
            <span className={cn("text-xs font-medium", compatible ? "text-emerald-700 dark:text-emerald-400" : "text-destructive")}>
              {compatible ? "Compatible" : groupKnown ? reason : "Enter the patient's group"}
            </span>
            {picked && (
              <Select value={picks[unit.id]} onValueChange={(value) => onChange({ ...picks, [unit.id]: value as Picks[number] })}>
                <SelectTrigger className="ml-auto h-8 w-40" aria-label={`Bench result for bag ${unit.bagNumber}`}><SelectValue /></SelectTrigger>
                <SelectContent>{RESULTS.map((r) => <SelectItem key={r} value={r} className="capitalize">{r}</SelectItem>)}</SelectContent>
              </Select>
            )}
          </li>
        );
      })}
    </ul>
  );
}
