import { Link } from "react-router-dom";
import { Moon, TriangleAlert } from "lucide-react";

import { cn } from "@/shared/lib/utils";
import { useNightStatus } from "../hooks/useNight";
import { isPast, timeOf, TONE, untilText } from "../lib/night-format";

/** One line on the main pharmacy page: when the night cycle opens or closes next. */
export function NightScheduleBanner() {
  const status = useNightStatus();
  if (!status.data) return null;
  const s = status.data;
  let tone: keyof typeof TONE = "muted";
  let text: string;
  if (s.cycle) {
    const overdue = isPast(s.now, s.nextCloseAt);
    tone = overdue ? "bad" : "good";
    text = overdue
      ? `Night cycle still open — auto-close was due at ${timeOf(s.nextCloseAt)}. Close it to get the stock back.`
      : `Night cycle open · ${s.autoCloseEnabled ? "auto-close" : "close"} at ${timeOf(s.nextCloseAt)} (${untilText(s.now, s.nextCloseAt ?? s.now)})`;
  } else if (s.autoOpenMissed) {
    tone = "bad";
    text = `The night cycle did not open at ${s.openTime} — open it from the night pharmacy page.`;
  } else {
    text = s.ranTonight
      ? "Tonight's night cycle has already run."
      : `Next ${s.autoOpenEnabled ? "auto-open" : "night cycle"} at ${s.openTime} (${untilText(s.now, s.nextOpenAt)}) — stock below par moves to the night pharmacy.`;
  }
  const Icon = tone === "bad" ? TriangleAlert : Moon;
  return (
    <Link
      to="/pharmacy/night"
      className={cn(
        "flex items-center gap-2 rounded-lg border px-3 py-2 text-sm transition-colors hover:brightness-95",
        TONE[tone],
      )}
    >
      <Icon className="size-4 shrink-0" aria-hidden="true" />
      <span className="tabular">{text}</span>
    </Link>
  );
}
