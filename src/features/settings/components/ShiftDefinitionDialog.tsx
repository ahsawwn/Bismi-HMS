import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/shared/components/ui/dialog";
import type { ShiftDefinition } from "@/features/shifts/schemas/shiftSchema";
import { ShiftDefinitionForm } from "./ShiftDefinitionForm";

interface ShiftDefinitionDialogProps {
  definition: ShiftDefinition | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

export function ShiftDefinitionDialog({
  definition,
  open,
  onOpenChange,
}: ShiftDefinitionDialogProps) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{definition ? "Edit shift type" : "Add shift type"}</DialogTitle>
          <DialogDescription>
            Labels can change; the code is the stable key stored on past shifts.
          </DialogDescription>
        </DialogHeader>
        {open && (
          <ShiftDefinitionForm
            key={definition?.id ?? "new"}
            definition={definition}
            onSaved={() => onOpenChange(false)}
          />
        )}
      </DialogContent>
    </Dialog>
  );
}
