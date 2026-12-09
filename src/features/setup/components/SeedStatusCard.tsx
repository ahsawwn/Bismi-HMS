import { useState } from "react";
import { format } from "date-fns";
import { DatabaseZap } from "lucide-react";
import { toast } from "sonner";

import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { useSeedBismiDefaults, useSeedStatus } from "../hooks/useSeed";
import type { SeedSummary } from "../schemas/seedSchema";
import { SeedCredentialsScreen } from "./SeedCredentialsScreen";

/** `created_at` is UTC `YYYY-MM-DD HH:MM:SS`. */
function loadedOn(stamp: string): string {
  const date = new Date(`${stamp.replace(" ", "T")}Z`);
  return Number.isNaN(date.getTime()) ? stamp : format(date, "d MMM yyyy");
}

/** Settings → About: load the Bismi defaults later if setup skipped them. */
export function SeedStatusCard() {
  const status = useSeedStatus();
  const seed = useSeedBismiDefaults();
  const [summary, setSummary] = useState<SeedSummary | null>(null);
  const data = status.data;
  const credentials = (
    <Dialog open={summary !== null}>
      <DialogContent size="complex" preventClose showCloseButton={false}>
        <DialogHeader>
          <DialogTitle>Staff accounts are ready</DialogTitle>
          <DialogDescription>Hand each person their own sign-in slip.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          {summary && <SeedCredentialsScreen summary={summary} onContinue={() => setSummary(null)} />}
        </DialogBody>
      </DialogContent>
    </Dialog>
  );
  // After a load the status refetches as "loaded"; the dialog stays up regardless.
  if (summary) return credentials;
  if (!data) return null;

  if (data.loaded) {
    return (
      <p className="text-xs text-muted-foreground">
        Bismi defaults loaded{data.loadedAt ? ` on ${loadedOn(data.loadedAt)}` : ""}.
      </p>
    );
  }
  // Only a fresh install (nothing but the admin) may load them.
  if (!data.canLoad) return null;

  const { preview } = data;
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <DatabaseZap className="size-4" aria-hidden="true" /> Bismi defaults not loaded
        </CardTitle>
        <CardDescription>
          Create the hospital's {preview.doctors.length} doctors, {preview.staff.length} staff, {preview.wards.length} wards
          and {preview.totalBeds} beds with their sign-in accounts.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button>Load Bismi defaults now</Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>Load Bismi Complex Hospital defaults?</AlertDialogTitle>
              <AlertDialogDescription>
                Doctors: {preview.doctors.map((d) => d.name).join(", ")}. Staff:{" "}
                {preview.staff.map((s) => s.name).join(", ")}. Every account gets the password{" "}
                {preview.defaultPassword} and must change it at first sign-in.
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>Cancel</AlertDialogCancel>
              <AlertDialogAction
                disabled={seed.isPending}
                onClick={() =>
                  seed.mutate(undefined, {
                    onSuccess: setSummary,
                    onError: (error) => toast.error(error.message),
                  })
                }
              >
                Load defaults
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
      </CardContent>
    </Card>
  );
}
