import { useState } from "react";
import { Clock4, Pencil, Plus } from "lucide-react";

import { usePermissions } from "@/features/auth/hooks/usePermissions";
import { useShiftDefinitions } from "@/features/shifts/hooks/useShifts";
import type { ShiftDefinition } from "@/features/shifts/schemas/shiftSchema";
import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Skeleton } from "@/shared/components/ui/skeleton";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/shared/components/ui/table";
import { DeleteShiftTypeButton } from "./DeleteShiftTypeButton";
import { ShiftDefinitionDialog } from "./ShiftDefinitionDialog";

export function ShiftDefinitions() {
  const definitions = useShiftDefinitions();
  const { canDelete } = usePermissions();
  const [editing, setEditing] = useState<ShiftDefinition | null>(null);
  const [open, setOpen] = useState(false);

  function openEditor(definition: ShiftDefinition | null) {
    setEditing(definition);
    setOpen(true);
  }

  return (
    <Card>
      <CardHeader className="flex flex-row items-center justify-between gap-3">
        <CardTitle>Shift types</CardTitle>
        <Button size="sm" onClick={() => openEditor(null)}>
          <Plus /> Add shift type
        </Button>
      </CardHeader>
      <CardContent>
        {definitions.isPending ? (
          <Skeleton className="h-48 w-full" />
        ) : definitions.isError ? (
          <EmptyState
            icon={Clock4}
            title="Could not load shift types"
            description={definitions.error.message}
          />
        ) : definitions.data?.length === 0 ? (
          <EmptyState
            icon={Clock4}
            title="No shift types"
            description="Add at least one shift type before opening a shift."
          />
        ) : (
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Code</TableHead>
                <TableHead>Label</TableHead>
                <TableHead className="w-24">Order</TableHead>
                <TableHead className="w-28">Status</TableHead>
                <TableHead className="w-24 text-right">Actions</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {definitions.data?.map((definition) => (
                <TableRow key={definition.id}>
                  <TableCell className="font-mono text-xs">{definition.code}</TableCell>
                  <TableCell className="font-medium">{definition.label}</TableCell>
                  <TableCell className="tabular">{definition.sortOrder}</TableCell>
                  <TableCell>
                    <Badge variant={definition.active ? "default" : "secondary"}>
                      {definition.active ? "Active" : "Inactive"}
                    </Badge>
                  </TableCell>
                  <TableCell className="text-right">
                    <div className="flex justify-end gap-1">
                      <Button
                        variant="ghost"
                        size="icon"
                        aria-label={`Edit ${definition.label}`}
                        onClick={() => openEditor(definition)}
                      >
                        <Pencil />
                      </Button>
                      {canDelete && <DeleteShiftTypeButton definition={definition} />}
                    </div>
                  </TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        )}
      </CardContent>
      <ShiftDefinitionDialog
        definition={editing}
        open={open}
        onOpenChange={(next) => {
          setOpen(next);
          if (!next) setEditing(null);
        }}
      />
    </Card>
  );
}
