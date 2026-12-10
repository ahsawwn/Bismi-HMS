import { MonitorCog, Power, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";

import { Alert, AlertDescription } from "@/shared/components/ui/alert";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { isDesktopShell } from "../api/desktopApi";
import { useDesktopPrefs, useSetAutostart, useSetMinimizeToTray } from "../hooks/useDesktopPrefs";

function ToggleRow(props: {
  id: string; label: string; hint: ReactNode; checked: boolean; disabled: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <div className="flex items-start gap-3">
      <Checkbox
        id={props.id}
        className="mt-0.5"
        checked={props.checked}
        disabled={props.disabled}
        onCheckedChange={(value) => props.onChange(value === true)}
      />
      <div className="space-y-1">
        <Label htmlFor={props.id} className="font-medium">{props.label}</Label>
        <div className="text-sm text-muted-foreground">{props.hint}</div>
      </div>
    </div>
  );
}

/** Settings → General: tray and auto-start for this PC (device-local, not the hospital DB). */
export function DesktopGeneralTab() {
  const prefs = useDesktopPrefs();
  const autostart = useSetAutostart();
  const minimize = useSetMinimizeToTray();

  if (!isDesktopShell()) {
    return (
      <Alert>
        <MonitorCog />
        <AlertDescription>
          These options belong to the desktop app on the server PC. Open Settings → General there.
        </AlertDescription>
      </Alert>
    );
  }
  if (prefs.isPending) return <Skeleton className="h-48 w-full" />;
  if (prefs.isError || !prefs.data) {
    return <p className="text-sm text-destructive">{prefs.error?.message ?? "Desktop settings unavailable"}</p>;
  }
  const data = prefs.data;

  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2">
          <Power className="size-4" aria-hidden="true" /> This PC
        </CardTitle>
        <CardDescription>
          Bismi always shows an icon in the system tray. Right-click it → Quit Bismi to stop the app
          and its server.
        </CardDescription>
      </CardHeader>
      <CardContent className="space-y-5">
        <ToggleRow
          id="autostart"
          label="Start Bismi automatically on Windows login"
          hint="The server starts automatically. Staff can access from browser without anyone logging in."
          checked={data.autostartEnabled}
          disabled={autostart.isPending}
          onChange={(value) => autostart.mutate(value)}
        />
        <ToggleRow
          id="minimize-to-tray"
          label="Close button minimizes to tray"
          hint="The window hides and the server keeps running for phones and other PCs."
          checked={data.minimizeToTray}
          disabled={minimize.isPending}
          onChange={(value) => minimize.mutate(value)}
        />
        {!data.minimizeToTray && (
          <Alert variant="destructive">
            <TriangleAlert />
            <AlertDescription>
              Closing the window will quit Bismi and stop the server: phones, Chromebooks and
              reception browsers lose access until the app is opened again.
            </AlertDescription>
          </Alert>
        )}
      </CardContent>
    </Card>
  );
}
