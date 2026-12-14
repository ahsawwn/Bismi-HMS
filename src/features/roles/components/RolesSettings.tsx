import { useState } from "react";
import { Pencil, Plus, ShieldCheck } from "lucide-react";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  Table, TableBody, TableCell, TableHead, TableHeader, TableRow,
} from "@/shared/components/ui/table";
import { useRoles } from "../hooks/useRoles";
import type { RoleDefinition } from "../schemas/roleSchema";
import { RecentRoleChanges } from "./RecentRoleChanges";
import { RoleDialog } from "./RoleDialog";

export function RolesSettings() {
  const roles = useRoles();
  const [editing, setEditing] = useState<RoleDefinition | null>(null);
  const [open, setOpen] = useState(false);

  function openEditor(role: RoleDefinition | null) {
    setEditing(role);
    setOpen(true);
  }

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-3">
        <CardTitle>Roles &amp; permissions</CardTitle>
        <Button size="sm" onClick={() => openEditor(null)}><Plus /> Add role</Button>
      </CardHeader>
      <CardContent>
        {roles.isPending ? (
          <Skeleton className="h-48 w-full" />
        ) : roles.isError ? (
          <EmptyState icon={ShieldCheck} title="Could not load roles" description={roles.error.message} />
        ) : (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Role</TableHead>
                <TableHead>Code</TableHead>
                <TableHead>Profile</TableHead>
                <TableHead>Permissions</TableHead>
                <TableHead className="w-24">Status</TableHead>
                <TableHead className="w-16 text-right">Edit</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {roles.data?.map((role) => (
                <TableRow key={role.code}>
                  <TableCell className="font-medium">{role.label}</TableCell>
                  <TableCell className="font-mono text-xs">{role.code}</TableCell>
                  <TableCell className="capitalize">{role.profile}</TableCell>
                  <TableCell className="tabular">{role.permissions.length}</TableCell>
                  <TableCell>
                    <Badge variant={role.active ? "default" : "secondary"}>
                      {role.active ? "Active" : "Inactive"}
                    </Badge>
                  </TableCell>
                  <TableCell className="text-right">
                    <Button
                      variant="ghost"
                      size="icon"
                      aria-label={`Edit ${role.label}`}
                      disabled={role.code === "admin"}
                      onClick={() => openEditor(role)}
                    >
                      <Pencil />
                    </Button>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
        <RecentRoleChanges />
      </CardContent>
      <RoleDialog
        key={editing?.code ?? "new"}
        role={editing}
        open={open}
        onOpenChange={(next) => {
          setOpen(next);
          if (!next) setEditing(null);
        }}
      />
    </Card>
  );
}
