import { Trash2 } from "lucide-react";
import { toast } from "sonner";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import {
  AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent,
  AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
  AlertDialogTrigger,
} from "@/shared/components/ui/alert-dialog";
import { Button } from "@/shared/components/ui/button";
import { useDeleteShift } from "../hooks/useShifts";

/** Admin-only cleanup for a mistaken open shift; recorded shifts stay immutable. */
export function DeleteShiftButton({ shiftId }: { shiftId: number }) {
  const { canDelete } = usePermissions();
  const deleteShift = useDeleteShift();

  if (!canDelete) return null;

  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button variant="ghost" size="sm" className="text-destructive">
          <Trash2 /> Delete shift
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Delete this open shift?</AlertDialogTitle>
          <AlertDialogDescription>
            Only an empty shift can be deleted. Visits and expenses must be removed first; closed
            shifts stay as financial records. This cannot be undone.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction
            variant="destructive"
            disabled={deleteShift.isPending}
            onClick={() =>
              deleteShift.mutate(shiftId, {
                onSuccess: () => toast.success("Shift deleted"),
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
