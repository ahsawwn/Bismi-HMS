import { Link } from "react-router-dom";

import type { AppDef } from "@/shared/components/shell/appRegistry";
import { cn } from "@/shared/lib/utils";

/** Home-screen tile (132px, 112px on short screens, a third of the row on phones): tinted square, large icon, label. */
export function AppTile({ app, to, badge }: { app: AppDef; to: string; badge: number }) {
  const Icon = app.icon;
  return (
    <Link
      to={to}
      title={app.description}
      className={cn(
        "relative flex aspect-square w-full flex-col items-center justify-center gap-2 md:gap-3 short:gap-2 rounded-2xl shadow-card transition-[box-shadow,transform] outline-none hover:scale-[1.02] hover:shadow-elevated active:scale-[0.98] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background motion-reduce:transform-none",
        app.color,
      )}
    >
      <Icon className="size-9 md:size-12 short:size-10" strokeWidth={1.6} aria-hidden="true" />
      <span className="max-w-full truncate px-1 text-[13px] font-medium text-foreground md:text-sm short:text-[13px]">{app.label}</span>
      {badge > 0 && (
        <span className="tabular absolute top-2 right-2 flex h-5 min-w-5 items-center justify-center rounded-full bg-destructive px-1.5 text-xs font-semibold text-white">
          {badge > 99 ? "99+" : badge}
        </span>
      )}
    </Link>
  );
}
