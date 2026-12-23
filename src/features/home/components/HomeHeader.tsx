import { Search } from "lucide-react";

import { openCommandPalette } from "@/features/search/lib/openCommandPalette";
import { LiveClock } from "@/shared/components/layout/LiveClock";
import { Button } from "@/shared/components/ui/button";
import { useNow } from "@/shared/hooks/useNow";
import { HOSPITAL_NAME } from "@/shared/lib/brand";

function greeting(hour: number): string {
  if (hour < 12) return "Good morning";
  return hour < 17 ? "Good afternoon" : "Good evening";
}

/** Greeting on the left, live clock on the right; the clock comes first on phones. */
export function HomeHeader({ fullName }: { fullName: string }) {
  const hour = new Date(useNow()).getHours();
  return (
    <header className="flex flex-col-reverse gap-5 md:flex-row md:items-end md:justify-between">
      <div className="min-w-0 space-y-1">
        <p className="text-sm font-medium text-primary">{HOSPITAL_NAME}</p>
        <h1 className="text-2xl font-semibold md:text-[28px] md:leading-9">{greeting(hour)}, {fullName}</h1>
      </div>
      <div className="flex shrink-0 items-start justify-between gap-4">
        <LiveClock className="text-[52px] md:text-right md:text-[44px] short:text-[36px]" />
        {/* md and up have the search box in the top bar. */}
        <Button
          variant="outline"
          size="icon"
          aria-label="Search"
          onClick={openCommandPalette}
          className="size-11 md:hidden"
        >
          <Search />
        </Button>
      </div>
    </header>
  );
}
