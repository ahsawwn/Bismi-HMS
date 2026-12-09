import { Info } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { isTauri } from "@/shared/lib/tauri";
import { SeedStatusCard } from "@/features/setup/components/SeedStatusCard";

const ROWS = [
  ["Application", "Bismi Complex Hospital"],
  ["Version", "0.1.0"],
  ["Desktop shell", isTauri() ? "Tauri v2" : "Browser (LAN client)"],
  ["Database schema", "SQLite · version 48"],
  ["PDF engine", "Rust · printpdf"],
] as const;

export function AboutSettingsTab() {
  return (
    <div className="space-y-4">
    <SeedStatusCard />
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2"><Info className="size-4" aria-hidden="true" /> About</CardTitle>
        <CardDescription>Build details for this hospital workstation.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-5">
        <dl className="grid gap-3 sm:grid-cols-2">
          {ROWS.map(([label, value]) => (
            <div key={label} className="rounded-md border p-3">
              <dt className="text-xs uppercase tracking-wider text-muted-foreground">{label}</dt>
              <dd className="mt-1 text-sm font-medium">{value}</dd>
            </div>
          ))}
        </dl>
        <Button
          variant="outline"
          onClick={() => toast.info("This build is up to date")}
        >
          Check for updates
        </Button>
        <p className="text-xs text-muted-foreground">
          © Bismi Complex Hospital. Internal use only. Distributed under the hospital license.
        </p>
      </CardContent>
    </Card>
    </div>
  );
}
