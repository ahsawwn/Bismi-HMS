import { cn } from "@/shared/lib/utils";

/** The tube's cap colour, as staff know it. The colour is data, not a theme colour. */
export function CapDot({ color, className }: { color: string | null | undefined; className?: string }) {
  return (
    <span
      aria-hidden
      className={cn("inline-block size-3 shrink-0 rounded-full border align-middle", className)}
      style={{ backgroundColor: color ?? "transparent" }}
    />
  );
}
