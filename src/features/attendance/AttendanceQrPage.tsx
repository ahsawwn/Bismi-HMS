import { Link } from "react-router-dom";
import { ArrowLeft, Maximize } from "lucide-react";

import { Button } from "@/shared/components/ui/button";
import { AttendanceQrDisplay } from "./components/qr/AttendanceQrDisplay";
import { StationNameEditor } from "./components/qr/StationNameEditor";

function goFullscreen() {
  void document.documentElement.requestFullscreen?.().catch(() => undefined);
}

/**
 * `/attendance-qr` (admin, reception): the attendance station for a spare
 * monitor at reception. Outside MainLayout, so it needs no open shift and
 * shows nothing but the code.
 */
export default function AttendanceQrPage() {
  return (
    <main className="relative flex min-h-dvh flex-col items-center justify-center bg-background p-6">
      <div className="absolute left-4 top-4 flex gap-2">
        <Button asChild size="sm" variant="ghost">
          <Link to="/attendance">
            <ArrowLeft /> Back
          </Link>
        </Button>
        <Button size="sm" variant="ghost" onClick={goFullscreen}>
          <Maximize /> Full screen
        </Button>
      </div>
      <div className="absolute right-4 top-4">
        <StationNameEditor />
      </div>
      <h1 className="mb-8 text-3xl font-semibold">Staff attendance</h1>
      <AttendanceQrDisplay size="full" />
    </main>
  );
}
