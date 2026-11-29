import { useState } from "react";
import { Download, Globe2, MonitorDown } from "lucide-react";

import { useInstallPrompt } from "@/shared/hooks/useInstallPrompt";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { isTauri } from "@/shared/lib/tauri";
import { ConnectionDialog } from "./ConnectionDialog";

export function InstallationSettingsTab() {
  const desktop = isTauri();
  const { canInstall, installed, install } = useInstallPrompt();
  const [connectionOpen, setConnectionOpen] = useState(false);

  const mode = desktop
    ? "Desktop app (Tauri) — runs the embedded LAN server"
    : installed
      ? "Installed web app (PWA) — LAN client"
      : "Browser tab — LAN client";

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <MonitorDown className="size-4" aria-hidden="true" /> This device
          </CardTitle>
          <CardDescription>{mode}</CardDescription>
        </CardHeader>
        {!desktop && (
          <CardContent>
            <Button type="button" variant="outline" disabled={!canInstall} onClick={() => void install()}>
              <Download /> {installed ? "Already installed" : "Install app on this device"}
            </Button>
            {!canInstall && !installed && (
              <p className="mt-2 text-sm text-muted-foreground">
                The browser has not offered installation yet. Open the app over HTTPS, or use the
                browser menu’s “Install” / “Add to home screen”.
              </p>
            )}
          </CardContent>
        )}
      </Card>
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Globe2 className="size-4" aria-hidden="true" /> Shared database
          </CardTitle>
          <CardDescription>
            Point this desktop at the owner PC’s server so every desk reads the same database.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <Button type="button" variant="outline" onClick={() => setConnectionOpen(true)}>
            Configure LAN connection
          </Button>
          <ConnectionDialog open={connectionOpen} onOpenChange={setConnectionOpen} />
        </CardContent>
      </Card>
    </div>
  );
}
