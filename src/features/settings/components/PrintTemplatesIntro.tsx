import { ArrowRight, LayoutTemplate, Settings2, Sparkles } from "lucide-react";
import { useNavigate } from "react-router-dom";

import { Button } from "@/shared/components/ui/button";
import { Card } from "@/shared/components/ui/card";

interface Props {
  total: number;
  customised: number;
  onPdfme: number;
}

function Stat({ label, value }: { label: string; value: number }) {
  return (
    <div className="rounded-lg border bg-card/80 px-3 py-2">
      <p className="text-xl font-semibold tabular text-card-foreground">{value}</p>
      <p className="text-xs text-muted-foreground">{label}</p>
    </div>
  );
}

export function PrintTemplatesIntro({ total, customised, onPdfme }: Props) {
  const navigate = useNavigate();

  return (
    <Card className="relative overflow-hidden border-primary/20 bg-gradient-to-br from-primary/10 via-card to-card p-5">
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="max-w-2xl space-y-2">
          <div className="flex items-center gap-2">
            <span className="flex size-9 items-center justify-center rounded-lg bg-primary/15 text-primary">
              <LayoutTemplate className="size-5" />
            </span>
            <div>
              <h2 className="text-lg font-semibold tracking-tight">Print templates</h2>
              <p className="text-sm text-muted-foreground">
                Refine every A4 and A5 document in the built-in designer. Switch a kind to
                pdfme only after comparing it with the Rust layout.
              </p>
            </div>
          </div>
          <div className="flex flex-wrap gap-2 pt-1">
            <Stat label="Templates" value={total} />
            <Stat label="Customised" value={customised} />
            <Stat label="On pdfme" value={onPdfme} />
          </div>
        </div>
        <div className="max-w-xs space-y-3 rounded-xl border bg-card/90 p-4 shadow-sm">
          <div className="flex items-center gap-2 text-sm font-medium">
            <Sparkles className="size-4 text-primary" />
            Thermal receipts
          </div>
          <p className="text-xs leading-relaxed text-muted-foreground">
            Thermal tokens and invoices use the raw ESC/POS layout. Logo, font, paper
            width, line spacing and printer name are configured there.
          </p>
          <Button
            size="sm"
            variant="outline"
            className="w-full justify-between"
            onClick={() => navigate("/settings/printing")}
          >
            <span className="flex items-center gap-2">
              <Settings2 className="size-4" /> Open receipt settings
            </span>
            <ArrowRight className="size-4" />
          </Button>
        </div>
      </div>
    </Card>
  );
}
