import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "@/shared/components/ui/alert-dialog";
import { formatMoney } from "@/shared/lib/utils";

/** Asked when a bundle costs more than its tests (e.g. an interpretation fee). */
export function CostlyBundleConfirm({
  open,
  sumPaise,
  pricePaise,
  onCancel,
  onConfirm,
}: {
  open: boolean;
  sumPaise: number;
  pricePaise: number;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  return (
    <AlertDialog open={open} onOpenChange={(next) => !next && onCancel()}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Bundle costs more than its tests</AlertDialogTitle>
          <AlertDialogDescription>
            Unusual — the bundle is {formatMoney(pricePaise)} while the tests cost {formatMoney(sumPaise)} separately.
            Keep it only if the profile adds a fee such as interpretation. Confirm?
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Change price</AlertDialogCancel>
          <AlertDialogAction onClick={onConfirm}>Save anyway</AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
