import type { ReactNode } from "react";

/** Scrolls a row into view and rings it when a notification pointed here. */
export function Highlight({ on, children }: { on: boolean; children: ReactNode }) {
  return (
    <div
      ref={on ? (node) => node?.scrollIntoView({ block: "nearest" }) : undefined}
      className={on ? "rounded-lg ring-2 ring-primary" : undefined}
    >
      {children}
    </div>
  );
}
