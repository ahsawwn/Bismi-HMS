import { useState } from "react";
import { Sparkles } from "lucide-react";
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
import { useSeedCommonLabTests } from "../../hooks/useLabCatalog";

/** Admin-only: adds the common Pakistani panel, skipping codes and names already present. */
export function SeedTestsButton({ variant = "outline" }: { variant?: "outline" | "default" }) {
  const [open, setOpen] = useState(false);
  const seed = useSeedCommonLabTests();
  const run = () =>
    seed.mutate(undefined, {
      onSuccess: (r) => {
        setOpen(false);
        toast.success(
          r.testsAdded + r.profilesAdded === 0
            ? "Nothing to add: the common tests are already in the catalog"
            : `Added ${r.testsAdded} tests and ${r.profilesAdded} profiles` +
                (r.duplicatesSkipped ? ` (${r.duplicatesSkipped} skipped as duplicates)` : ""),
        );
      },
      onError: (error) => toast.error(error.message),
    });
  return (
    <>
      <Button size="sm" variant={variant} onClick={() => setOpen(true)}>
        <Sparkles /> Seed common tests
      </Button>
      <AlertDialog open={open} onOpenChange={(next) => !seed.isPending && setOpen(next)}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Seed common Pakistani tests?</AlertDialogTitle>
            <AlertDialogDescription>
              Adds CBC, LFT, RFT, Lipid, TFT, Diabetes, Urine Complete, Dengue and Typhoid tests with
              reference ranges and profiles. Tests whose code or name already exists are skipped, and
              nothing already in the catalog is changed. Review the prices afterwards.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={seed.isPending}>Cancel</AlertDialogCancel>
            <Button onClick={run} loading={seed.isPending}>Seed tests</Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  );
}
