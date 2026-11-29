import { Settings } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { SettingsTabShell } from "./components/SettingsTabShell";
import { SETTINGS_TABS } from "./settings-tabs";
import { PageContainer } from "@/shared/components/layout/PageContainer";

export default function SettingsPage() {
  const auth = useAuthStatus();
  const isAdmin = auth.data?.currentUser?.role === "admin";

  return (
    <PageContainer max="narrow">
      <PageHeader
        title="Settings"
        description="Hospital configuration, catalogs, backups and the audit log."
      />
      {!isAdmin ? (
        <EmptyState
          icon={Settings}
          title="Admin access required"
          description="Ask an administrator to open hospital settings or manage backups."
        />
      ) : (
        <Tabs defaultValue="hospital" orientation="vertical" className="flex flex-col gap-6 md:flex-row">
          <TabsList className="flex h-auto w-full shrink-0 flex-row gap-1 overflow-x-auto md:w-52 md:flex-col md:items-stretch md:overflow-visible">
            {SETTINGS_TABS.map(({ value, label, icon: Icon }) => (
              <TabsTrigger
                key={value}
                value={value}
                className="h-9 shrink-0 justify-start gap-2 px-3 text-sm data-[state=active]:bg-primary/10 data-[state=active]:text-primary"
              >
                <Icon className="size-4 shrink-0" aria-hidden="true" />
                <span className="whitespace-nowrap">{label}</span>
              </TabsTrigger>
            ))}
          </TabsList>
          <div className="min-w-0 flex-1">
            {SETTINGS_TABS.map((tab) => (
              <TabsContent key={tab.value} value={tab.value} className="mt-0">
                <SettingsTabShell title={tab.title} description={tab.description}>
                  {tab.content}
                </SettingsTabShell>
              </TabsContent>
            ))}
          </div>
        </Tabs>
      )}
    </PageContainer>
  );
}
