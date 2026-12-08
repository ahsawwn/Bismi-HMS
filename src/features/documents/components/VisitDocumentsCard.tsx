import { format } from "date-fns";
import { ExternalLink, FileText } from "lucide-react";
import { toast } from "sonner";

import { parseUtcStamp } from "@/features/attendance/lib/time";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { useOpenDocument, useVisitDocuments } from "../hooks/useDocuments";
import { kindIcon, kindLabel } from "../lib/documentKinds";

/** Compact list of the PDFs generated for this visit; hidden until there is one. */
export function VisitDocumentsCard({ visitId }: { visitId: number }) {
  const documents = useVisitDocuments(visitId);
  const open = useOpenDocument();
  if (!documents.data || documents.data.length === 0) return null;

  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-2 text-base">
          <FileText className="size-4" /> Documents
        </CardTitle>
      </CardHeader>
      <CardContent>
        <ul className="divide-y">
          {documents.data.map((doc) => {
            const Icon = kindIcon(doc.kind);
            return (
              <li key={doc.id} className="flex items-center gap-3 py-2">
                <Icon className="size-4 shrink-0 text-muted-foreground" />
                <span className="flex-1 text-sm font-medium">{kindLabel(doc.kind)}</span>
                <span className="tabular text-xs text-muted-foreground">
                  {format(parseUtcStamp(doc.createdAt), "dd MMM, HH:mm")}
                </span>
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => open.mutate(doc, { onError: (error) => toast.error(error.message) })}
                >
                  <ExternalLink /> Open
                </Button>
              </li>
            );
          })}
        </ul>
      </CardContent>
    </Card>
  );
}
