import { Skeleton } from "@/shared/components/ui/skeleton";

/** Card-shaped placeholders while the queue loads. */
export function QueueBoardSkeleton({ className }: { className: string }) {
  return (
    <div className={className} role="status" aria-label="Loading queue">
      {[0, 1, 2].map((key) => <Skeleton key={key} className="h-56 rounded-xl" />)}
    </div>
  );
}
