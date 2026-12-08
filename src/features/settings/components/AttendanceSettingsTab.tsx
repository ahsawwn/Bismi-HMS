import { useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { qrKeys } from "@/features/attendance/hooks/useQrAttendance";
import {
  DEFAULT_DEVICE_ID, setStationDeviceId, useStationDeviceId,
} from "@/features/attendance/lib/stationDevice";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { useSettings, useUpdateSettings } from "../hooks/useSettings";

const TOGGLES = [
  ["qr_attendance.enabled", "QR attendance", "true",
    "Check-in, check-out, pause and shift close need the attendance screen's QR (or its 6-digit code). Off: check-in is free and closing needs a reception OTP."],
  ["qr_attendance.require_lan", "Phones must be on the hospital network", "true",
    "A scan from outside the hospital LAN is refused."],
  ["qr_attendance.otp_fallback", "Manual OTP fallback", "false",
    "Also accept reception-issued OTPs while QR is on (deprecated; for broken stations)."],
] as const;

const NUMBERS = [
  ["qr_attendance.token_ttl_seconds", "Code lifetime (seconds)", "60"],
  ["qr_attendance.refresh_interval_seconds", "Screen refresh (seconds)", "45"],
] as const;

/** Settings → Attendance: QR switches and timings, and this PC's station name. */
export function AttendanceSettingsTab() {
  const settings = useSettings();
  const update = useUpdateSettings();
  const queryClient = useQueryClient();
  const deviceId = useStationDeviceId();
  const [draft, setDraft] = useState<Record<string, string>>({});
  const [device, setDevice] = useState<string | null>(null);
  const data = settings.data;

  function save(entries: { key: string; value: string }[], label: string) {
    update.mutate(entries, {
      onSuccess: () => {
        toast.success(`${label} saved`);
        setDraft({});
        void queryClient.invalidateQueries({ queryKey: qrKeys.settings });
      },
      onError: (error) => toast.error(error.message),
    });
  }

  function saveDevice() {
    try {
      setStationDeviceId(device ?? deviceId);
      setDevice(null);
      toast.success("This PC's station name saved");
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Invalid name");
    }
  }

  return (
    <div className="space-y-4">
      <Card>
        <CardHeader>
          <CardTitle>QR attendance</CardTitle>
          <CardDescription>
            Codes work once and expire quickly; the screen at reception refreshes before they do and
            right after each scan. Admins can always close shifts and approve override requests.
          </CardDescription>
        </CardHeader>
        <CardContent className="grid gap-4 sm:grid-cols-2">
          {settings.isPending && <Skeleton className="h-24 sm:col-span-2" />}
          {data && TOGGLES.map(([key, label, fallback, hint]) => (
            <Label key={key} className="flex items-start gap-2 text-sm font-normal sm:col-span-2">
              <Checkbox
                checked={(data[key] ?? fallback) === "true"}
                disabled={update.isPending}
                onCheckedChange={(checked) => save([{ key, value: checked === true ? "true" : "false" }], label)}
              />
              <span>
                <span className="font-medium">{label}</span>
                <span className="block text-muted-foreground">{hint}</span>
              </span>
            </Label>
          ))}
          {data && NUMBERS.map(([key, label, fallback]) => (
            <div key={key} className="flex flex-col gap-1.5">
              <Label htmlFor={key}>{label}</Label>
              <Input
                id={key}
                inputMode="numeric"
                className="tabular"
                value={draft[key] ?? data[key] ?? fallback}
                onChange={(event) => setDraft({ ...draft, [key]: event.target.value })}
              />
            </div>
          ))}
          {data && (
            <div className="sm:col-span-2">
              <Button
                size="sm"
                disabled={Object.keys(draft).length === 0}
                loading={update.isPending}
                onClick={() => save(Object.entries(draft).map(([key, value]) => ({ key, value: value.trim() })), "Timings")}
              >
                Save timings
              </Button>
            </div>
          )}
        </CardContent>
      </Card>
      <Card>
        <CardHeader>
          <CardTitle>This PC as an attendance station</CardTitle>
          <CardDescription>
            Each reception PC shows its own code. Give every station a different name; it is stored on
            this PC only. Open the station at <span className="font-mono">/attendance-qr</span>.
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-wrap items-end gap-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="station-device">Station name</Label>
            <Input
              id="station-device"
              className="w-64 font-mono"
              placeholder={DEFAULT_DEVICE_ID}
              value={device ?? deviceId}
              onChange={(event) => setDevice(event.target.value)}
            />
          </div>
          <Button size="sm" variant="outline" disabled={device === null} onClick={saveDevice}>
            Save
          </Button>
        </CardContent>
      </Card>
    </div>
  );
}
