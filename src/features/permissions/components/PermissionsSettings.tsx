import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { PermissionAuditTable } from "./PermissionAuditTable";
import { RoleDefaultsPane } from "./RoleDefaultsPane";
import { UserOverridesPane } from "./UserOverridesPane";

/** Settings → Permissions: role defaults, per-user overrides and their audit trail. */
export function PermissionsSettings() {
  return (
    <Tabs defaultValue="roles" className="space-y-4">
      <TabsList>
        <TabsTrigger value="roles">Role defaults</TabsTrigger>
        <TabsTrigger value="users">User overrides</TabsTrigger>
        <TabsTrigger value="audit">Audit log</TabsTrigger>
      </TabsList>
      <TabsContent value="roles"><RoleDefaultsPane /></TabsContent>
      <TabsContent value="users"><UserOverridesPane /></TabsContent>
      <TabsContent value="audit"><PermissionAuditTable /></TabsContent>
    </Tabs>
  );
}
