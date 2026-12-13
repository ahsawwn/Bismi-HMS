import { useEffect, useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { ControlledMoneyInput } from "@/shared/components/ui/money-input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import type { ExternalCost } from "../api/vialApi";
import { useExternalCosts, useSetExternalCost } from "../hooks/useVials";

/** Admin: what the external lab charges the hospital per referral test. */
export function ExternalCostsCard() {
  const costs = useExternalCosts();
  return (
    <Card>
      <CardHeader>
        <CardTitle>External lab costs</CardTitle>
        <CardDescription>
          What the external lab charges the hospital per test. Used to suggest each dispatch's bill; patients'
          prices are set in the test catalog.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-2">
        {costs.isPending ? (
          <Skeleton className="h-24 w-full" />
        ) : costs.isError ? (
          <p className="text-sm text-destructive">{costs.error.message}</p>
        ) : costs.data.length === 0 ? (
          <p className="text-sm text-muted-foreground">No referral (lab-only) tests in the catalog.</p>
        ) : (
          costs.data.map((cost) => <CostRow key={cost.labTestId} cost={cost} />)
        )}
      </CardContent>
    </Card>
  );
}

function CostRow({ cost }: { cost: ExternalCost }) {
  const [value, setValue] = useState(cost.externalCostPaise);
  const save = useSetExternalCost();
  useEffect(() => setValue(cost.externalCostPaise), [cost.externalCostPaise]);
  return (
    <div className="flex items-center gap-3 text-sm">
      <span className="flex-1">
        {cost.name}
        {cost.code && <span className="ml-2 font-mono text-xs text-muted-foreground">{cost.code}</span>}
      </span>
      <ControlledMoneyInput aria-label={`External cost of ${cost.name}`} className="w-32" value={value} onChange={setValue} />
      <Button
        size="sm"
        variant="outline"
        disabled={value === cost.externalCostPaise}
        loading={save.isPending}
        onClick={() =>
          save.mutate(
            { labTestId: cost.labTestId, paise: value },
            { onSuccess: () => toast.success("Cost saved"), onError: (error) => toast.error(error.message) },
          )
        }
      >
        Save
      </Button>
    </div>
  );
}
