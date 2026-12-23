import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Checkbox } from "@/shared/components/ui/checkbox";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useLabProfiles, useUpdateLabProfile } from "../hooks/useLabs";
import { profileToForm } from "../lib/lab-profile-form";
import type { LabTest } from "../schemas/labSchema";

/** Most tests are ordered through a profile, not standalone: offered right
 *  after a brand-new test is saved, so adding it is one extra click. */
export function SaveAndAddToProfileDialog({ test, onClose }: { test: LabTest; onClose: () => void }) {
  const profiles = useLabProfiles();
  const update = useUpdateLabProfile();
  const [picked, setPicked] = useState<Set<number>>(new Set());
  const active = (profiles.data ?? []).filter((profile) => profile.active);

  const submit = async () => {
    try {
      for (const profile of active.filter((p) => picked.has(p.id))) {
        const fields = profileToForm(profile);
        await update.mutateAsync({
          id: profile.id,
          input: { ...fields, testIds: [...new Set([...fields.testIds, test.id])] },
        });
      }
      toast.success(picked.size === 1 ? "Added to 1 profile" : `Added to ${picked.size} profiles`);
      onClose();
    } catch (error) {
      toast.error((error as Error).message);
    }
  };

  return (
    <Dialog open onOpenChange={(next) => !next && onClose()}>
      <DialogContent size="sm">
        <DialogHeader>
          <DialogTitle>Add "{test.name}" to a profile?</DialogTitle>
          <DialogDescription>Most tests are ordered as part of a bundle, not standalone. Pick any profiles this one belongs in — or skip.</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <FormErrorBanner mutation={update} />
          {profiles.isPending && <Skeleton className="h-24 w-full" />}
          {profiles.data && active.length === 0 && (
            <p className="text-sm text-muted-foreground">No profile exists yet.</p>
          )}
          <ul className="max-h-64 divide-y overflow-y-auto rounded-md border text-sm">
            {active.map((profile) => (
              <li key={profile.id} className="flex items-center gap-3 px-3 py-2">
                <Checkbox
                  checked={picked.has(profile.id)}
                  onCheckedChange={(checked) =>
                    setPicked((prev) => {
                      const next = new Set(prev);
                      if (checked === true) next.add(profile.id);
                      else next.delete(profile.id);
                      return next;
                    })
                  }
                />
                <span className="font-medium">{profile.name}</span>
                {profile.code && <span className="font-mono text-xs text-muted-foreground">{profile.code}</span>}
              </li>
            ))}
          </ul>
        </DialogBody>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>Skip</Button>
          <Button disabled={picked.size === 0} loading={update.isPending} onClick={submit}>
            Add to {picked.size || ""} profile{picked.size === 1 ? "" : "s"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
