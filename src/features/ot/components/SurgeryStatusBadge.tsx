import { Badge } from "@/shared/components/ui/badge";
import { cn } from "@/shared/lib/utils";
import { STATUS_CLASS, STATUS_LABEL } from "../lib/ot";
import type { Surgery } from "../schemas/otSchema";

export function SurgeryStatusBadge({ surgery }: { surgery: Pick<Surgery, "status" | "surgeonSignatureAt"> }) {
  return (
    <span className="inline-flex items-center gap-1">
      <Badge variant="outline" className={cn("border-transparent", STATUS_CLASS[surgery.status])}>
        {STATUS_LABEL[surgery.status]}
      </Badge>
      {surgery.surgeonSignatureAt && <Badge variant="outline">Signed</Badge>}
    </span>
  );
}
