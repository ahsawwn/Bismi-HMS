import { useState } from "react";
import { Send } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useAwaitingDispatch, useCreateDispatch } from "../hooks/useVials";
import { utcStamp } from "../lib/when";
import { CapDot } from "./CapDot";

/** Collected referral tubes not yet sent; tick them and send them as one dispatch. */
export function AwaitingTubesCard() {
  const awaiting = useAwaitingDispatch();
  const create = useCreateDispatch();
  const [picked, setPicked] = useState<number[]>([]);
  const [notes, setNotes] = useState("");
  const tubes = awaiting.data ?? [];
  const toggle = (id: number) =>
    setPicked((current) => (current.includes(id) ? current.filter((item) => item !== id) : [...current, id]));

  function send() {
    create.mutate(
      { ids: picked, notes: notes.trim() || null },
      {
        onSuccess: (dispatch) => {
          toast.success(`Dispatch #${dispatch.id} to ${dispatch.labName} recorded`);
          setPicked([]);
          setNotes("");
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>Waiting to go</CardTitle>
        <CardDescription>Referral tubes collected here and not yet sent to the external lab.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-3">
        {awaiting.isPending ? (
          <Skeleton className="h-20 w-full" />
        ) : awaiting.isError ? (
          <p className="text-sm text-destructive">{awaiting.error.message}</p>
        ) : tubes.length === 0 ? (
          <p className="text-sm text-muted-foreground">Nothing waiting.</p>
        ) : (
          <>
            {tubes.map((tube) => (
              <label key={tube.id} className="flex items-start gap-3 cursor-pointer rounded-lg border p-4 text-sm transition-colors hover:bg-accent/50">
                <Checkbox checked={picked.includes(tube.id)} onCheckedChange={() => toggle(tube.id)} className="mt-0.5" />
                <span className="flex-1 space-y-0.5">
                  <span className="flex flex-wrap items-center gap-2">
                    <CapDot color={tube.capColor} />
                    <span className="font-mono">{tube.barcode}</span>
                    <span className="text-muted-foreground">{tube.vialTypeName} · visit #{tube.visitId}</span>
                  </span>
                  <span className="block text-xs text-muted-foreground">
                    {tube.testNames.join(", ")} · drawn {utcStamp(tube.collectedAt)}
                  </span>
                </span>
              </label>
            ))}
            <div className="flex flex-col gap-2 sm:flex-row">
              <Input placeholder="Notes (rider, box…)" value={notes} maxLength={300}
                onChange={(event) => setNotes(event.target.value)} />
              <Button type="button" onClick={send} disabled={picked.length === 0} loading={create.isPending}>
                <Send /> Send {picked.length || ""} tube{picked.length === 1 ? "" : "s"}
              </Button>
            </div>
          </>
        )}
      </CardContent>
    </Card>
  );
}
