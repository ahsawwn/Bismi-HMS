import { useState } from "react";
import { Search } from "lucide-react";

import { Input } from "@/shared/components/ui/input";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { useFrequentLabTests } from "../../hooks/useFrequentLabTests";
import type { LabProfile, LabTest } from "../../schemas/labSchema";
import { filterProfiles, groupTests } from "./browse";
import { FrequentList } from "./FrequentList";
import { ProfileCardGrid } from "./ProfileCardGrid";
import { TestGroupList } from "./TestGroupList";
import type { TestSelection } from "./useTestSelection";

/**
 * Scrollable, searchable test picker: Individual Tests grouped by category,
 * Profiles as cards, and this month's Frequently Ordered. One search box
 * filters all three tabs. Used wherever tests are ordered.
 */
export function LabTestBrowser({
  tests,
  profiles,
  loading,
  selection,
  showPrices,
  readOnly = false,
  listClassName = "max-h-[55vh]",
}: {
  tests: LabTest[] | undefined;
  profiles: LabProfile[] | undefined;
  loading: boolean;
  selection: TestSelection;
  showPrices: boolean;
  readOnly?: boolean;
  listClassName?: string;
}) {
  const [query, setQuery] = useState("");
  const frequent = useFrequentLabTests();
  // Referral (lab_only) tests are ordered only from the lab's Referral Tests flow.
  const orderable = (tests ?? []).filter((test) => test.visibility !== "lab_only");
  const groups = groupTests(orderable, query);
  const shownProfiles = filterProfiles(profiles ?? [], query);
  const testCount = groups.reduce((sum, g) => sum + g.tests.length, 0);
  const scroll = `overflow-y-auto pr-1 ${listClassName}`;

  return (
    <div className="space-y-3">
      <div className="relative">
        <Search className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
        <Input
          className="pl-9"
          placeholder="Search tests or profiles by name or code…"
          value={query}
          onChange={(event) => setQuery(event.target.value)}
          aria-label="Search tests and profiles"
        />
      </div>
      {loading ? (
        <div className="space-y-2">
          <Skeleton className="h-10" />
          <Skeleton className="h-10" />
          <Skeleton className="h-10" />
        </div>
      ) : (
        <Tabs defaultValue="tests">
          <TabsList>
            <TabsTrigger value="tests">Individual Tests ({testCount})</TabsTrigger>
            <TabsTrigger value="profiles">Profiles ({shownProfiles.length})</TabsTrigger>
            <TabsTrigger value="frequent">Frequently Ordered</TabsTrigger>
          </TabsList>
          <TabsContent value="tests" className={scroll}>
            <TestGroupList
              groups={groups}
              selection={selection}
              showPrices={showPrices}
              readOnly={readOnly}
              searching={query.trim().length > 0}
            />
          </TabsContent>
          <TabsContent value="profiles" className={scroll}>
            <ProfileCardGrid profiles={shownProfiles} selection={selection} showPrices={showPrices} readOnly={readOnly} />
          </TabsContent>
          <TabsContent value="frequent" className={scroll}>
            <FrequentList
              frequent={frequent.data}
              tests={orderable}
              query={query}
              selection={selection}
              showPrices={showPrices}
              readOnly={readOnly}
            />
          </TabsContent>
        </Tabs>
      )}
    </div>
  );
}
