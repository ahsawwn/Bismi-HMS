import { Link } from "react-router-dom";

import type { AppDef } from "@/shared/components/shell/appRegistry";
import { cn } from "@/shared/lib/utils";

/** 132px home-screen tile: tinted square, large icon, label. */
export function AppTile({ app, to, badge }: { app: AppDef; to: string; badge: number }) {
  const Icon = app.icon;
  return (
    <Link
      to={to}
      title={app.description}
      className={cn(
        "relative flex size-33 flex-col items-center justify-center gap-3 rounded-2xl shadow-card transition-[box-shadow,transform] outline-none hover:scale-[1.02] hover:shadow-elevated active:scale-[0.98] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background motion-reduce:transform-none",
        app.color,
      )}
    >
      <Icon className="size-12" strokeWidth={1.6} aria-hidden="true" />
      <span className="text-sm font-medium text-foreground">{app.label}</span>
      {badge > 0 && (
        <span className="tabular absolute top-2 right-2 flex h-5 min-w-5 items-center justify-center rounded-full bg-destructive px-1.5 text-xs font-semibold text-white">
          {badge > 99 ? "99+" : badge}
        </span>
      )}
    </Link>
  );
}
