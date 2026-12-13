import { useState } from "react";
import { TestTubes } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { CollectVialInput } from "../api/vialApi";
import { useRecordCollection, useVialRequirements } from "../hooks/useVials";
import { CollectedTubes } from "./CollectedTubes";
import { RequirementRows } from "./RequirementRows";

/** Desk or lab records the tubes drawn for a visit's lab orders, by barcode. */
export function CollectSamplesDialog({ visitId, canReject }: { visitId: number; canReject: boolean }) {
  const [open, setOpen] = useState(false);
  const [codes, setCodes] = useState<Record<string, string>>({});
  const needs = useVialRequirements(visitId, open);
  const record = useRecordCollection();
  const data = needs.data;

  const slots = (data?.required ?? []).flatMap((group) =>
    Array.from({ length: Math.max(0, group.quantity - group.collected) }, (_, index) => ({
      key: `${group.vialType.id}:${group.referral}:${index}`,
      vial: { vialTypeId: group.vialType.id, referral: group.referral },
    })),
  );
  const chosen: CollectVialInput[] = slots.flatMap(({ key, vial }) => {
    const barcode = codes[key]?.trim();
    if (barcode) return [{ ...vial, barcode }];
    return data && !data.barcodeRequired ? [vial] : [];
  });

  function close(next: boolean) {
    setOpen(next);
    if (!next) {
      setCodes({});
      record.reset();
    }
  }

  function submit() {
    record.mutate(
      { visitId, vials: chosen },
      {
        onSuccess: () => {
          toast.success(`${chosen.length} tube(s) recorded`);
          setCodes({});
        },
        onError: (error) => toast.error(error.message),
      },
    );
  }

  return (
    <Dialog open={open} onOpenChange={close}>
      <DialogTrigger asChild>
        <Button size="sm" variant="outline">
          <TestTubes /> Samples
        </Button>
      </DialogTrigger>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>Sample tubes</DialogTitle>
          <DialogDescription>
            Scan or type the barcode on each tube as it is drawn. Referral tubes go to the external lab.
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="space-y-5">
          <FormErrorBanner mutation={record} />
          {needs.isPending ? (
            <Skeleton className="h-32 w-full" />
          ) : needs.isError ? (
            <p className="text-sm text-destructive">{needs.error.message}</p>
          ) : (
            <>
              <RequirementRows requirements={needs.data} codes={codes} onCode={(key, value) =>
                setCodes((current) => ({ ...current, [key]: value }))} />
              <CollectedTubes vials={needs.data.collected} canReject={canReject} />
            </>
          )}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => close(false)}>
            Close
          </Button>
          <Button type="button" onClick={submit} disabled={chosen.length === 0} loading={record.isPending}>
            Record {chosen.length > 0 ? chosen.length : ""} tube{chosen.length === 1 ? "" : "s"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
