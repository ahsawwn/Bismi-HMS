import { CircleAlert } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/shared/components/ui/alert";
import { useBloodSettings } from "../hooks/useBloodBank";

/** Reads stay open while the blood bank is off; every write is refused by the server. */
export function BloodDisabledNotice() {
  const settings = useBloodSettings();
  if (settings.data?.enabled !== false) return null;
  return (
    <Alert>
      <CircleAlert className="size-4" aria-hidden="true" />
      <AlertTitle>Blood bank is switched off</AlertTitle>
      <AlertDescription>Records stay readable. An admin can switch it on in Settings → Blood Bank.</AlertDescription>
    </Alert>
  );
}
