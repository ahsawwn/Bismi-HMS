import { useEffect, useState } from "react";
import { QrCode, RotateCw } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { cn } from "@/shared/lib/utils";
import { useQrSettings, useStationQr } from "../../hooks/useQrAttendance";
import { deviceLabel, useStationDeviceId } from "../../lib/stationDevice";
import { CountdownRing } from "./CountdownRing";

const SIZES = { card: 150, full: 360 } as const;

/** Re-renders once a second for the countdown (a UI clock, not a fetch). */
function useSecondTick() {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(timer);
  }, []);
  return now;
}

/**
 * The attendance station: a one-time QR (and its 6-digit code) that staff
 * scan with the Bismi app to check in, check out, pause or close their shift.
 * It refreshes before the code expires and at once after a scan spends it.
 */
export function AttendanceQrDisplay({ size = "card" }: { size?: keyof typeof SIZES }) {
  const settings = useQrSettings();
  const deviceId = useStationDeviceId();
  const enabled = settings.data?.enabled === true;
  const qr = useStationQr(deviceId, settings.data?.refreshSeconds, enabled);
  const now = useSecondTick();
  const px = SIZES[size];
  const full = size === "full";

  if (settings.data && !enabled) {
    return (
      <p className="text-sm text-muted-foreground">
        QR attendance is off. An admin can switch it on in Settings → Attendance.
      </p>
    );
  }
  if (qr.isError) {
    return (
      <div className="flex flex-col items-center gap-2 text-center">
        <p className="text-sm text-destructive">Could not show a code: {qr.error.message}</p>
        <Button size="sm" variant="outline" onClick={() => qr.refetch()}>
          <RotateCw /> Try again
        </Button>
      </div>
    );
  }
  if (!qr.data) return <Skeleton className="rounded-lg" style={{ width: px + 24, height: px + 24 }} />;

  const refresh = qr.data.refreshSeconds;
  const left = Math.max(0, Math.ceil(refresh - (now - qr.dataUpdatedAt) / 1000));
  return (
    <div className={cn("flex flex-col items-center text-center", full ? "gap-6" : "gap-3")}>
      <CountdownRing size={px + (full ? 48 : 24)} fraction={left / refresh}>
        <img
          src={qr.data.qrDataUrl}
          alt="Attendance QR code"
          width={px}
          height={px}
          className={cn("rounded-md bg-white [image-rendering:pixelated]", qr.isFetching && "opacity-60")}
        />
      </CountdownRing>
      <div className="flex flex-col items-center gap-1">
        <p className={cn("font-medium", full ? "text-2xl" : "text-sm")}>
          <QrCode className="mr-1.5 inline size-[1em] align-[-0.125em]" aria-hidden="true" />
          Scan with your Bismi app to check in or out
        </p>
        <p className={cn("text-muted-foreground", full ? "text-lg" : "text-xs")}>
          No camera? Type this code:
        </p>
        <p
          className={cn("tabular font-mono font-semibold tracking-[0.3em]", full ? "text-6xl" : "text-2xl")}
          aria-label={`Manual code ${qr.data.manualCode.split("").join(" ")}`}
        >
          {qr.data.manualCode}
        </p>
        <p className={cn("tabular text-muted-foreground", full ? "text-base" : "text-xs")}>
          Location: {deviceLabel(qr.data.deviceId)} · Valid for {left} more seconds
        </p>
      </div>
    </div>
  );
}
