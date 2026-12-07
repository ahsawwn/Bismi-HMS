import { useRef } from "react";
import { ImagePlus, X } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/shared/components/ui/button";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { addUltrasoundImages, removeUltrasoundImage } from "../api/gynecApi";
import { useGynecMutation, useUltrasoundImage } from "../hooks/useGynec";
import type { UltrasoundReport } from "../schemas/gynecSchema";

const MAX = 4;

function readAsBase64(file: File): Promise<{ mime: string; data: string }> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve({ mime: file.type, data: String(reader.result) });
    reader.onerror = () => reject(new Error(`Could not read ${file.name}`));
    reader.readAsDataURL(file);
  });
}

function Thumb({ reportId, index, onRemove }: { reportId: number; index: number; onRemove?: () => void }) {
  const image = useUltrasoundImage(reportId, index);
  return (
    <div className="relative aspect-[4/3] overflow-hidden rounded-md border bg-muted">
      {image.isPending ? <Skeleton className="size-full" /> : image.isError ? (
        <p className="p-2 text-xs text-destructive">{image.error.message}</p>
      ) : (
        <img src={`data:${image.data.mime};base64,${image.data.data}`} alt={`Ultrasound image ${index + 1}`} className="size-full object-contain" />
      )}
      {onRemove && (
        <Button type="button" size="icon-sm" variant="secondary" className="absolute top-1 right-1" aria-label={`Remove image ${index + 1}`} onClick={onRemove}>
          <X />
        </Button>
      )}
    </div>
  );
}

/** Up to four JPG/PNG images, saved as files on the host; the first two print. */
export function UltrasoundImages({ report, editable }: { report: UltrasoundReport; editable: boolean }) {
  const input = useRef<HTMLInputElement>(null);
  const add = useGynecMutation((images: { mime: string; data: string }[]) => addUltrasoundImages(report.id, images));
  const remove = useGynecMutation((index: number) => removeUltrasoundImage(report.id, index));

  async function choose(files: FileList | null) {
    if (!files?.length) return;
    const picked = Array.from(files).slice(0, MAX - report.imageCount);
    try {
      add.mutate(await Promise.all(picked.map(readAsBase64)), {
        onSuccess: () => toast.success("Images added"),
        onError: (error) => toast.error(error.message),
      });
    } catch (error) {
      toast.error((error as Error).message);
    }
    if (input.current) input.current.value = "";
  }

  return (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <p className="text-sm font-medium">Images ({report.imageCount}/{MAX})</p>
        {editable && report.imageCount < MAX && (
          <Button type="button" size="sm" variant="outline" loading={add.isPending} onClick={() => input.current?.click()}>
            <ImagePlus /> Add images
          </Button>
        )}
      </div>
      <input ref={input} type="file" accept="image/jpeg,image/png" multiple hidden onChange={(e) => void choose(e.target.files)} />
      {report.imageCount === 0 ? (
        <p className="text-xs text-muted-foreground">No images attached.</p>
      ) : (
        <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
          {Array.from({ length: report.imageCount }, (_, index) => (
            <Thumb key={`${report.id}-${index}-${report.imageCount}`} reportId={report.id} index={index}
              onRemove={editable ? () => remove.mutate(index, { onError: (error) => toast.error(error.message) }) : undefined} />
          ))}
        </div>
      )}
    </div>
  );
}
