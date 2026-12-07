import { CircleSlash } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { useOtSettings } from "../hooks/useOt";

export function OtDisabledNotice() {
  const settings = useOtSettings();
  if (settings.data?.enabled !== false) return null;
  return (
    <Alert>
      <CircleSlash />
      <AlertTitle>Surgery / OT is switched off</AlertTitle>
      <AlertDescription>Records stay readable; new bookings and theatre actions are refused. Turn it on in Settings → OT.</AlertDescription>
    </Alert>
  );
}
