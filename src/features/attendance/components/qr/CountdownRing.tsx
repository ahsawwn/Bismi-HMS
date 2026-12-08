import type { ReactNode } from "react";

import { cn } from "@/shared/lib/utils";

/**
 * A ring around the QR that empties as the code's refresh nears. `fraction`
 * is the share of time left (1 → full ring).
 */
export function CountdownRing({
  size, fraction, children, className,
}: { size: number; fraction: number; children: ReactNode; className?: string }) {
  const stroke = Math.max(4, Math.round(size / 60));
  const radius = size / 2 - stroke;
  const circumference = 2 * Math.PI * radius;
  const left = Math.min(1, Math.max(0, fraction));
  return (
    <div className={cn("relative grid place-items-center", className)} style={{ width: size, height: size }}>
      <svg width={size} height={size} className="absolute inset-0 -rotate-90" aria-hidden="true">
        <circle cx={size / 2} cy={size / 2} r={radius} fill="none" strokeWidth={stroke} className="stroke-muted" />
        <circle
          cx={size / 2}
          cy={size / 2}
          r={radius}
          fill="none"
          strokeWidth={stroke}
          strokeLinecap="round"
          strokeDasharray={circumference}
          strokeDashoffset={circumference * (1 - left)}
          className={cn("transition-[stroke-dashoffset] duration-1000 ease-linear", left < 0.2 ? "stroke-destructive" : "stroke-primary")}
        />
      </svg>
      {children}
    </div>
  );
}
