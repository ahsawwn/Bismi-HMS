import type { LucideIcon } from "lucide-react";

import { Card, CardContent } from "@/shared/components/ui/card";

type Props = { icon: LucideIcon; label: string; value: string | number; hint?: string };

export function StatTile({ icon: Icon, label, value, hint }: Props) {
  return (
    <Card>
      <CardContent className="flex items-start gap-3">
        <Icon className="mt-0.5 size-5 text-muted-foreground" />
        <div className="min-w-0">
          <p className="text-sm text-muted-foreground">{label}</p>
          <p className="tabular truncate text-2xl font-semibold">{value}</p>
          {hint && <p className="truncate text-xs text-muted-foreground">{hint}</p>}
        </div>
      </CardContent>
    </Card>
  );
}
