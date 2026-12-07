import { useState } from "react";
import { toast } from "sonner";

import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { useDeleteLabTest } from "../../hooks/useLabCatalog";
import type { LabTest } from "../../schemas/labSchema";

/** Strong confirm: the admin types the test's code (or name) to delete it. */
export function DeleteTestDialog({
  test,
  open,
  onOpenChange,
  onDeleted,
}: {
  test: LabTest;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onDeleted: () => void;
}) {
  const [typed, setTyped] = useState("");
  const remove = useDeleteLabTest();
  const word = test.code ?? test.name;
  const matches = typed.trim().toLowerCase() === word.toLowerCase();

  return (
    <AlertDialog
      open={open}
      onOpenChange={(next) => {
        if (!next) setTyped("");
        onOpenChange(next);
      }}
    >
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete {test.name}?</AlertDialogTitle>
          <AlertDialogDescription>
            It has never been ordered, so nothing on a report or invoice uses it. This cannot be undone.
            To keep the history of a used test, deactivate it instead.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <div className="grid gap-1.5">
          <Label htmlFor="delete-test-word">
            Type <span className="font-mono font-semibold">{word}</span> to confirm
          </Label>
          <Input id="delete-test-word" value={typed} onChange={(e) => setTyped(e.target.value)} autoComplete="off" />
        </div>
        <AlertDialogFooter>
          <AlertDialogCancel disabled={remove.isPending}>Cancel</AlertDialogCancel>
          <Button
            variant="destructive"
            disabled={!matches}
            loading={remove.isPending}
            onClick={() =>
              remove.mutate(test.id, {
                onSuccess: () => {
                  toast.success(`${test.name} deleted`);
                  onOpenChange(false);
                  onDeleted();
                },
                onError: (error) => toast.error(error.message),
              })
            }
          >
            Delete test
          </Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
