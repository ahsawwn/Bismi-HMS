import { useState } from "react";
import { Ban, CircleCheck, Copy, Pencil, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { Badge } from "@/shared/components/ui/badge";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader } from "@/shared/components/ui/card";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { formatMoney } from "@/shared/lib/utils";
import { useBulkUpdateLabTests } from "../../hooks/useLabCatalog";
import { canonicalCategory } from "../../lib/lab-catalog";
import type { LabTest } from "../../schemas/labSchema";
import { LabTestDialog } from "../LabTestDialog";
import { DeleteTestDialog } from "./DeleteTestDialog";
import { TestBasicView } from "./TestBasicView";
import { TestFormulaTab } from "./TestFormulaTab";
import { TestPreviewTab } from "./TestPreviewTab";
import { TestRangesTab } from "./TestRangesTab";

export function TestDetailPanel({
  test,
  canManage,
  isAdmin,
  showPrice,
  onDeleted,
}: {
  test: LabTest;
  canManage: boolean;
  isAdmin: boolean;
  showPrice: boolean;
  onDeleted: () => void;
}) {
  const [editing, setEditing] = useState(false);
  const [duplicating, setDuplicating] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const bulk = useBulkUpdateLabTests();
  const toggleActive = () =>
    bulk.mutate(
      { testIds: [test.id], action: test.active ? "deactivate" : "activate" },
      {
        onSuccess: () =>
          toast.success(test.active ? `${test.name} hidden from new orders` : `${test.name} available again`),
        onError: (error) => toast.error(error.message),
      },
    );

  return (
    <Card className="gap-0 py-0">
      <CardHeader className="gap-3 border-b py-4">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="min-w-0 space-y-1">
            <h2 className="text-lg font-semibold leading-tight">{test.name}</h2>
            <div className="flex flex-wrap items-center gap-1.5 text-sm text-muted-foreground">
              {test.code && <Badge variant="secondary" className="font-mono">{test.code}</Badge>}
              <span>{canonicalCategory(test.category) ?? test.category ?? "Uncategorised"}</span>
              {showPrice && <span className="tabular">· {formatMoney(test.pricePaise ?? 0)}</span>}
              <Badge variant={test.isExternal ? "outline" : "secondary"}>
                {test.isExternal ? "IDC" : "In-house"}
              </Badge>
              {!test.active && <Badge variant="outline">Inactive</Badge>}
            </div>
          </div>
          {canManage && (
            <div className="flex flex-wrap gap-2">
              <Button size="sm" variant="outline" onClick={() => setEditing(true)}>
                <Pencil /> Edit
              </Button>
              <Button size="sm" variant="outline" onClick={() => setDuplicating(true)}>
                <Copy /> Duplicate
              </Button>
              <Button size="sm" variant="outline" onClick={toggleActive} loading={bulk.isPending}>
                {test.active ? <><Ban /> Deactivate</> : <><CircleCheck /> Activate</>}
              </Button>
              {isAdmin && test.orderCount === 0 && (
                <Button size="sm" variant="ghost" className="text-destructive" onClick={() => setDeleting(true)}>
                  <Trash2 /> Delete
                </Button>
              )}
            </div>
          )}
        </div>
      </CardHeader>
      <CardContent className="py-4">
        <Tabs key={test.id} defaultValue="basic">
          <TabsList>
            <TabsTrigger value="basic">Basic</TabsTrigger>
            <TabsTrigger value="ranges">Reference ranges</TabsTrigger>
            {test.formula && <TabsTrigger value="formula">Formula</TabsTrigger>}
            <TabsTrigger value="preview">Preview</TabsTrigger>
          </TabsList>
          <TabsContent value="basic" className="pt-3">
            <TestBasicView test={test} showPrice={showPrice} />
          </TabsContent>
          <TabsContent value="ranges" className="pt-3">
            <TestRangesTab test={test} canManage={canManage} canSetPrice={isAdmin} />
          </TabsContent>
          {test.formula && (
            <TabsContent value="formula" className="pt-3">
              <TestFormulaTab test={test} canManage={canManage} canSetPrice={isAdmin} />
            </TabsContent>
          )}
          <TabsContent value="preview" className="pt-3">
            <TestPreviewTab test={test} />
          </TabsContent>
        </Tabs>
      </CardContent>
      {editing && <LabTestDialog key={test.id} test={test} open onOpenChange={setEditing} />}
      {duplicating && <LabTestDialog key={`dup-${test.id}`} duplicateFrom={test} open onOpenChange={setDuplicating} />}
      <DeleteTestDialog test={test} open={deleting} onOpenChange={setDeleting} onDeleted={onDeleted} />
    </Card>
  );
}
