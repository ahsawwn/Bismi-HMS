import { useState } from "react";

import {
  Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
} from "@/shared/components/ui/command";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { Button } from "@/shared/components/ui/button";
import { FormErrorBanner, FormLabel } from "@/shared/components/ui/form";
import { Textarea } from "@/shared/components/ui/textarea";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { cn } from "@/shared/lib/utils";
import { useGrantPermission, usePermissionCatalogue } from "../hooks/usePermissionAdmin";
import { categoryLabel } from "../lib/permissionLabels";

export function GrantPermissionDialog({
  userId,
  userName,
  held,
  onClose,
}: {
  userId: number;
  userName: string;
  held: Set<string>;
  onClose: () => void;
}) {
  const catalogue = usePermissionCatalogue();
  const grant = useGrantPermission();
  const [chosen, setChosen] = useState<string | null>(null);
  const [notes, setNotes] = useState("");
  const guard = useDirtyGuard(Boolean(chosen || notes), onClose);

  function submit(event: React.FormEvent) {
    event.preventDefault();
    if (!chosen) return;
    grant.mutate({ userId, permissionName: chosen, notes: notes.trim() || undefined }, { onSuccess: onClose });
  }

  return (
    <>
      <Dialog open onOpenChange={(open) => !open && guard.requestClose()}>
        <DialogContent {...guard.contentProps} preventClose={grant.isPending}>
          <form onSubmit={submit}>
            <DialogHeader>
              <DialogTitle>Grant permission</DialogTitle>
              <DialogDescription>Adds one permission to {userName} on top of their role.</DialogDescription>
            </DialogHeader>
            <DialogBody className="space-y-4">
              <FormErrorBanner mutation={grant} />
              <div className="grid gap-1.5">
                <FormLabel required>Permission</FormLabel>
                <Command className="rounded-md border">
                  <CommandInput placeholder="Search permissions…" />
                  <CommandList className="max-h-64">
                    <CommandEmpty>No permission found.</CommandEmpty>
                    {(catalogue.data ?? []).map((group) => {
                      const open = group.permissions.filter((p) => !held.has(p.name));
                      if (open.length === 0) return null;
                      return (
                        <CommandGroup key={group.category} heading={categoryLabel(group.category)}>
                          {open.map((p) => (
                            <CommandItem
                              key={p.name}
                              value={`${p.displayName} ${p.name}`}
                              onSelect={() => setChosen(p.name)}
                              className={cn(chosen === p.name && "bg-accent font-medium")}
                            >
                              {p.displayName}
                              {p.sensitive && <span className="ml-auto text-xs text-muted-foreground">Sensitive</span>}
                            </CommandItem>
                          ))}
                        </CommandGroup>
                      );
                    })}
                  </CommandList>
                </Command>
              </div>
              <div className="grid gap-1.5">
                <FormLabel htmlFor="grant-notes">Notes</FormLabel>
                <Textarea id="grant-notes" maxLength={500} value={notes} onChange={(e) => setNotes(e.target.value)} />
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose} disabled={grant.isPending}>Cancel</Button>
              <Button type="submit" disabled={!chosen} loading={grant.isPending}>Grant</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
    </>
  );
}
