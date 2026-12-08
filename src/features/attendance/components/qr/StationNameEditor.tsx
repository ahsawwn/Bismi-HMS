import { useState } from "react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { deviceLabel, setStationDeviceId, useStationDeviceId } from "../../lib/stationDevice";

/**
 * Which reception PC this station is (stored on this PC only), so two
 * stations each show their own code. Reception sets it here; admins also in
 * Settings → Attendance.
 */
export function StationNameEditor() {
  const deviceId = useStationDeviceId();
  const [draft, setDraft] = useState<string | null>(null);

  if (draft === null) {
    return (
      <Button size="sm" variant="ghost" onClick={() => setDraft(deviceId)}>
        Station: {deviceLabel(deviceId)}
      </Button>
    );
  }
  const save = () => {
    try {
      setStationDeviceId(draft);
      setDraft(null);
    } catch (error) {
      toast.error(error instanceof Error ? error.message : "Invalid name");
    }
  };
  return (
    <form
      className="flex items-center gap-2"
      onSubmit={(event) => {
        event.preventDefault();
        save();
      }}
    >
      <Input
        autoFocus
        aria-label="Station name"
        className="h-8 w-48 font-mono"
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
      />
      <Button size="sm" type="submit">Save</Button>
      <Button size="sm" type="button" variant="ghost" onClick={() => setDraft(null)}>Cancel</Button>
    </form>
  );
}
