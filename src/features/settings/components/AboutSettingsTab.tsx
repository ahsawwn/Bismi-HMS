import { useState } from "react";
import { Info, RefreshCw } from "lucide-react";

import { isDesktopShell } from "@/features/desktop/api/desktopApi";
import { RequirePermission } from "@/features/permissions/components/RequirePermission";
import { UpdateDetailsDialog } from "@/features/updates/components/UpdateDetailsDialog";
import { useUpdateCheck } from "@/features/updates/hooks/useUpdateCheck";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { isTauri } from "@/shared/lib/tauri";
import { SeedStatusCard } from "@/features/setup/components/SeedStatusCard";

const APP_VERSION = __APP_VERSION__;

const ROWS = [
  ["Application", "Bismi Complex Hospital"],
  ["Version", APP_VERSION],
  ["Desktop shell", isTauri() ? "Tauri v2" : "Browser (LAN client)"],
  ["Database schema", "SQLite · version 48"],
  ["PDF engine", "Rust · printpdf"],
] as const;

export function AboutSettingsTab() {
  const [detailsOpen, setDetailsOpen] = useState(false);
  const desktop = isDesktopShell();
  const update = useUpdateCheck(desktop);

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
        {desktop && (
          <div className="flex flex-wrap items-center gap-3">
            <Button
              variant="outline"
              onClick={() => void update.refetch()}
              loading={update.isFetching}
            >
              <RefreshCw /> Check for updates
            </Button>
            {update.data?.available && update.data.latestVersion && (
              <RequirePermission permission="manage_settings" action="update the app">
                <Button onClick={() => setDetailsOpen(true)}>
                  Update now — v{update.data.latestVersion}
                </Button>
              </RequirePermission>
            )}
            <span className="text-xs text-muted-foreground">
              {update.data?.lastChecked
                ? `Last checked: ${new Date(update.data.lastChecked).toLocaleString()}`
                : update.isFetching
                  ? "Checking…"
                  : "Not checked yet"}
            </span>
          </div>
        )}
        <p className="text-xs text-muted-foreground">
          © Bismi Complex Hospital. Internal use only. Distributed under the hospital license.
          Update guide: docs/releasing.md
        </p>
      </CardContent>
    </Card>
    {update.data?.available && update.data.latestVersion && (
      <UpdateDetailsDialog info={update.data} open={detailsOpen} onOpenChange={setDetailsOpen} />
    )}
    </div>
  );
}
