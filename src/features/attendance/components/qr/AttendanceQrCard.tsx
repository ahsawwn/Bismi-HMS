import { Link } from "react-router-dom";
import { Expand } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useQrSettings } from "../../hooks/useQrAttendance";
import { AttendanceQrDisplay } from "./AttendanceQrDisplay";

/** Small attendance station on the reception dashboard; hidden while QR is off. */
export function AttendanceQrCard() {
  const settings = useQrSettings();
  if (!settings.data?.enabled) return null;
  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-2">
        <CardTitle>Staff attendance</CardTitle>
        <Button asChild size="sm" variant="outline">
          <Link to="/attendance-qr">
            <Expand /> Full screen
          </Link>
        </Button>
      </CardHeader>
      <CardContent className="flex justify-center">
        <AttendanceQrDisplay size="card" />
      </CardContent>
    </Card>
  );
}
