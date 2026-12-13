import { Controller, type Control } from "react-hook-form";

import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { formatMoney } from "@/shared/lib/utils";
import { useIvAdditives } from "../hooks/useIv";
import type { CreateIvRecordingInput, IvAdditiveInput, IvFluid } from "../schemas/ivSchema";
import { IvAdditiveChips } from "./IvAdditiveChips";
import { IvAdditivePicker } from "./IvAdditivePicker";

/** Volume/rate/duration, additive chips and the live running total shown
 * once a catalog fluid is picked. Split out of RecordIvDialog to stay under
 * the file size cap. */
export function IvFluidOrderFields({
  control,
  fluid,
  volumeMl,
  rateMlHr,
  addedAdditives,
  onAddAdditive,
  onRemoveAdditive,
}: {
  control: Control<CreateIvRecordingInput>;
  fluid: IvFluid;
  volumeMl: number | null;
  rateMlHr: number | null;
  addedAdditives: IvAdditiveInput[];
  onAddAdditive: (additive: IvAdditiveInput) => void;
  onRemoveAdditive: (index: number) => void;
}) {
  const durationHours = volumeMl && rateMlHr ? Math.round((volumeMl / rateMlHr) * 10) / 10 : null;

  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        <div className="space-y-1.5">
          <Label htmlFor="iv-volume">Volume (ml)</Label>
          <Controller
            control={control}
            name="volumeMl"
            render={({ field }) => (
              <Input
                id="iv-volume"
                type="number"
                value={field.value ?? ""}
                onChange={(event) => field.onChange(event.target.value ? Number(event.target.value) : null)}
              />
            )}
          />
        </div>
        <div className="space-y-1.5">
          <Label htmlFor="iv-rate">Rate (ml/hr)</Label>
          <Controller
            control={control}
            name="rateMlHr"
            render={({ field }) => (
              <Input
                id="iv-rate"
                type="number"
                value={field.value ?? ""}
                onChange={(event) => field.onChange(event.target.value ? Number(event.target.value) : null)}
              />
            )}
          />
        </div>
      </div>
      {durationHours != null && <p className="text-sm text-muted-foreground">Duration: ~{durationHours} hr</p>}
      <div className="space-y-2">
        <div className="flex items-center justify-between">
          <Label>Additives</Label>
          <IvAdditivePicker
            onAdd={onAddAdditive}
            excludeIds={addedAdditives.map((item) => item.additiveId).filter((id): id is number => id != null)}
          />
        </div>
        <IvAdditiveChips
          commonAdditiveIds={fluid.commonAdditiveIds}
          added={addedAdditives}
          onAdd={onAddAdditive}
          onRemove={onRemoveAdditive}
        />
      </div>
      <p className="text-sm font-medium">
        {fluid.name} {volumeMl ? `${volumeMl}ml` : ""}
        {addedAdditives.length > 0 && ` + ${addedAdditives.map((a) => a.name).join(" + ")}`}
        {" → "}
        <IvTotal fluid={fluid} additives={addedAdditives} />
      </p>
    </>
  );
}

function IvTotal({ fluid, additives }: { fluid: IvFluid; additives: IvAdditiveInput[] }) {
  // Only a catalog-matched additive (additiveId set) is priced; a custom,
  // free-typed one adds 0 here and is booked at 0 on the server too.
  const catalog = useIvAdditives();
  const total =
    fluid.pricePaise +
    additives.reduce((sum, item) => {
      const match = item.additiveId ? (catalog.data ?? []).find((row) => row.id === item.additiveId) : undefined;
      return sum + (match?.pricePaise ?? 0);
    }, 0);
  return <>{formatMoney(total)}</>;
}
