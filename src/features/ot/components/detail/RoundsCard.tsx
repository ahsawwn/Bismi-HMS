import { Activity } from "lucide-react";

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { localStamp, titleCase } from "../../lib/ot";
import type { PostOpRound } from "../../schemas/otSchema";

function vitalsLine(round: PostOpRound) {
  const v = round.vitals;
  if (!v) return null;
  return [
    v.temp != null && `T ${v.temp} °C`, v.bp && `BP ${v.bp}`, v.pulse != null && `P ${v.pulse}`,
    v.spo2 != null && `SpO₂ ${v.spo2}%`, v.painScore != null && `Pain ${v.painScore}/10`,
  ].filter(Boolean).join(" · ");
}

/** Nursing post-op rounds (recorded on the ward nurse's phone), oldest first. */
export function RoundsCard({ rounds }: { rounds: PostOpRound[] }) {
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2 text-base"><Activity className="size-4" /> Post-op rounds</CardTitle>
        <CardDescription>Added by the ward nurse on the phone app; append-only.</CardDescription>
      </CardHeader>
      <CardContent>
        {rounds.length === 0 ? (
          <p className="text-sm text-muted-foreground">No rounds recorded yet.</p>
        ) : (
          <ol className="space-y-3">
            {rounds.map((round) => (
              <li key={round.id} className="border-l-2 pl-3 text-sm">
                <p className="text-muted-foreground">{localStamp(round.recordedAt)} · {round.recordedByName}</p>
                {vitalsLine(round) && <p className="tabular">{vitalsLine(round)}</p>}
                <p>
                  Wound: {titleCase(round.woundStatus)}
                  {round.drainOutputMl != null && ` · Drain ${round.drainOutputMl} ml`}
                  {round.urineOutputMl != null && ` · Urine ${round.urineOutputMl} ml`}
                </p>
                {round.painManagement && <p>Pain management: {round.painManagement}</p>}
                {round.notes && <p className="whitespace-pre-wrap">{round.notes}</p>}
              </li>
            ))}
          </ol>
        )}
      </CardContent>
    </Card>
  );
}
