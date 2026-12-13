import { Pencil } from "lucide-react";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useVialTypes } from "../hooks/useVials";
import { CapDot } from "./CapDot";
import { VialTypeDialog } from "./VialTypeDialog";

/** Settings: the tube types the lab draws into (EDTA, serum, citrate…). */
export function VialTypesCard() {
  const types = useVialTypes(true);
  return (
    <Card>
      <CardHeader className="flex-row items-start justify-between gap-4">
        <div className="space-y-1.5">
          <CardTitle>Sample tubes</CardTitle>
          <CardDescription>Tube types; each test lists its tubes in the test catalog.</CardDescription>
        </div>
        <VialTypeDialog type={null} trigger={<Button size="sm">Add tube type</Button>} />
      </CardHeader>
      <CardContent className="space-y-2">
        {types.isPending ? (
          <Skeleton className="h-24 w-full" />
        ) : types.isError ? (
          <p className="text-sm text-destructive">{types.error.message}</p>
        ) : (
          types.data.map((type) => (
            <div key={type.id} className="flex items-center gap-3 rounded-md border px-3 py-2 text-sm">
              <CapDot color={type.capColor} className="size-4" />
              <span className="font-mono text-xs">{type.code}</span>
              <span className="font-medium">{type.name}</span>
              {type.defaultVolumeMl !== null && (
                <span className="tabular text-muted-foreground">{type.defaultVolumeMl} mL</span>
              )}
              {!type.active && <Badge variant="outline">Inactive</Badge>}
              <span className="ml-auto truncate text-xs text-muted-foreground">{type.commonUses}</span>
              <VialTypeDialog
                type={type}
                trigger={
                  <Button size="icon" variant="ghost" aria-label={`Edit ${type.name}`}>
                    <Pencil />
                  </Button>
                }
              />
            </div>
          ))
        )}
      </CardContent>
    </Card>
  );
}
