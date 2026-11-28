import { Settings } from "lucide-react";

import { useAuthStatus } from "@/features/auth/hooks/useAuth";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import {
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
} from "@/shared/components/ui/tabs";
import { RolesSettings } from "@/features/roles/components/RolesSettings";
import { AuditLogTable } from "./components/AuditLogTable";
import { BackupPanel } from "./components/BackupPanel";
import { GeneralSettings } from "./components/GeneralSettings";
import { PrintingSettings } from "./components/PrintingSettings";
import { ShiftDefinitions } from "./components/ShiftDefinitions";

export default function SettingsPage() {
  const auth = useAuthStatus();
  const isAdmin = auth.data?.currentUser?.role === "admin";

  return (
    <div className="space-y-6">
      <PageHeader
        title="Settings"
        description="Hospital details, printing, shift types, backups and the audit log."
      />
      {!isAdmin ? (
        <EmptyState
          icon={Settings}
          title="Admin access required"
          description="Ask an administrator to open hospital settings or manage backups."
        />
      ) : (
        <Tabs defaultValue="general">
          <TabsList>
            <TabsTrigger value="general">General</TabsTrigger>
            <TabsTrigger value="printing">Printing</TabsTrigger>
            <TabsTrigger value="shifts">Shift types</TabsTrigger>
            <TabsTrigger value="roles">Roles</TabsTrigger>
            <TabsTrigger value="backup">Backup &amp; Restore</TabsTrigger>
            <TabsTrigger value="audit">Audit Log</TabsTrigger>
          </TabsList>
          <TabsContent value="general">
            <GeneralSettings />
          </TabsContent>
          <TabsContent value="printing">
            <PrintingSettings />
          </TabsContent>
          <TabsContent value="shifts">
            <ShiftDefinitions />
          </TabsContent>
          <TabsContent value="roles">
            <RolesSettings />
          </TabsContent>
          <TabsContent value="backup">
            <BackupPanel />
          </TabsContent>
          <TabsContent value="audit">
            <AuditLogTable />
          </TabsContent>
        </Tabs>
      )}
    </div>
  );
}
