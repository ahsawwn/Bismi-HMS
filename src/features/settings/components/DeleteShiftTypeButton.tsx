import { Trash2 } from "lucide-react";
import { toast } from "sonner";

import { useDeleteShiftDefinition } from "@/features/shifts/hooks/useShifts";
import type { ShiftDefinition } from "@/features/shifts/schemas/shiftSchema";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";

/** Used shift types stay as history; only unused ones can be deleted. */
export function DeleteShiftTypeButton({ definition }: { definition: ShiftDefinition }) {
  const deleteDefinition = useDeleteShiftDefinition();

  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button
          variant="ghost"
          size="icon"
          aria-label={`Delete ${definition.label}`}
          className="text-destructive"
        >
          <Trash2 />
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete this shift type?</AlertDialogTitle>
          <AlertDialogDescription>
            {definition.code} is removed permanently. Types used by recorded shifts cannot be
            deleted; deactivate them instead.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={deleteDefinition.isPending}
            onClick={() =>
              deleteDefinition.mutate(definition.id, {
                onSuccess: () => toast.success("Shift type deleted"),
                onError: (error) => toast.error(error.message),
              })
            }
          >
            Delete
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
