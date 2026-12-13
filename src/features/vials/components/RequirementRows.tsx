import { CheckCircle2, TriangleAlert } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Input } from "@/shared/components/ui/input";
import type { CollectionRequirements } from "../api/vialApi";
import { CapDot } from "./CapDot";

/** One block per tube group the visit's tests need, with a barcode box per missing tube. */
export function RequirementRows({
  requirements,
  codes,
  onCode,
}: {
  requirements: CollectionRequirements;
  codes: Record<string, string>;
  onCode: (key: string, value: string) => void;
}) {
  const { required, unconfiguredTests, barcodeRequired } = requirements;
  return (
    <div className="space-y-3">
      {required.length === 0 && (
        <p className="text-sm text-muted-foreground">No tubes are set for these tests.</p>
      )}
      {required.map((group) => {
        const missing = Math.max(0, group.quantity - group.collected);
        return (
          <div key={`${group.vialType.id}:${group.referral}`} className="space-y-2 rounded-lg border p-3">
            <div className="flex flex-wrap items-center gap-2 text-sm">
              <CapDot color={group.vialType.capColor} />
              <span className="font-medium">{group.vialType.name}</span>
              <span className="tabular text-muted-foreground">
                {group.quantity} × {group.volumeMl} mL
              </span>
              {group.referral && <Badge variant="secondary">External lab</Badge>}
              {missing === 0 && (
                <span className="ml-auto flex items-center gap-1 text-xs text-muted-foreground">
                  <CheckCircle2 className="size-4" /> Collected
                </span>
              )}
            </div>
            <p className="text-xs text-muted-foreground">{group.testNames.join(", ")}</p>
            {Array.from({ length: missing }, (_, index) => {
              const key = `${group.vialType.id}:${group.referral}:${index}`;
              return (
                <Input
                  key={key}
                  aria-label={`Barcode for ${group.vialType.name} tube ${index + 1}`}
                  placeholder={barcodeRequired ? "Scan barcode" : "Barcode (blank = number it for me)"}
                  autoComplete="off"
                  className="font-mono uppercase"
                  maxLength={40}
                  value={codes[key] ?? ""}
                  onChange={(event) => onCode(key, event.target.value)}
                />
              );
            })}
          </div>
        );
      })}
      {unconfiguredTests.length > 0 && (
        <p className="flex items-start gap-2 text-sm text-muted-foreground">
          <TriangleAlert className="mt-0.5 size-4 shrink-0" />
          No tube set for {unconfiguredTests.join(", ")}. Ask the lab which tube to use.
        </p>
      )}
    </div>
  );
}
