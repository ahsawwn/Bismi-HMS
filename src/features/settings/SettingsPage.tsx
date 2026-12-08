import { ChevronRight, Settings } from "lucide-react";
import { Link, Navigate, useParams } from "react-router-dom";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { SettingsReadOnlyBanner } from "@/features/permissions/components/SettingsReadOnlyBanner";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { SettingsDirtyGuard } from "./components/SettingsDirtyGuard";
import { SettingsPills, SettingsRail } from "./components/SettingsRail";
import { SettingsTabShell } from "./components/SettingsTabShell";
import { DEFAULT_SETTINGS_TAB, findSettingsTab } from "./settings-tabs";

/**
 * Settings is URL-driven: /settings/:tab. It is not a drill-down, so there is
 * no back arrow and never navigate(-1) — the rail is the navigation.
 */
export default function SettingsPage() {
  const { tab: slug } = useParams<{ tab: string }>();
  const auth = useAuthStatus();
  const isAdmin = auth.data?.currentUser?.role === "admin";
  const tab = findSettingsTab(slug);

  if (!tab) return <Navigate to={`/settings/${DEFAULT_SETTINGS_TAB}`} replace />;

  if (!isAdmin) {
    return (
      <PageContainer max="narrow">
        <PageHeader title="Settings" description="Hospital configuration, catalogs, backups and the audit log." />
        <EmptyState
          icon={Settings}
          title="Admin access required"
          description="Ask an administrator to open hospital settings or manage backups."
        />
      </PageContainer>
    );
  }

  return (
    <PageContainer max="full">
      <SettingsDirtyGuard>
        <SettingsPills />
        <div className="flex gap-8 2xl:gap-12">
          <SettingsRail />
          <div className="min-w-0 flex-1">
            <div className="mx-auto w-full max-w-3xl space-y-4">
              <nav aria-label="Breadcrumb" className="flex items-center gap-1 text-sm text-muted-foreground">
                <Link to="/settings" className="hover:text-foreground">Settings</Link>
                <ChevronRight className="size-3.5" aria-hidden="true" />
                <span className="text-foreground">{tab.label}</span>
              </nav>
              <SettingsReadOnlyBanner />
              <SettingsTabShell key={tab.value} title={tab.title} description={tab.description}>
                {tab.content}
              </SettingsTabShell>
            </div>
          </div>
        </div>
      </SettingsDirtyGuard>
    </PageContainer>
  );
}
