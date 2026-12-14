import { useState } from "react";
import { Controller, useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { Save } from "lucide-react";
import { toast } from "sonner";

import { ApiError } from "@/shared/lib/api";
import type { Capability } from "@/features/auth/schemas/authSchema";
import { Button } from "@/shared/components/ui/button";
import {
  Dialog, DialogBody,
  DialogContent, DialogDescription, DialogFooter,
  DialogHeader, DialogTitle,
} from "@/shared/components/ui/dialog";
import { FormErrorBanner } from "@/shared/components/ui/form";
import { useDirtyGuard } from "@/shared/hooks/useDirtyGuard";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from "@/shared/components/ui/select";
import { useCreateRole, useRoleProfiles, useUpdateRole } from "../hooks/useRoles";
import { CriticalCapabilityConfirmDialog } from "./CriticalCapabilityConfirmDialog";
import { RoleActiveToggle } from "./RoleActiveToggle";
import { RolePermissionPicker } from "./RolePermissionPicker";
import {
  criticalRemovalDetailSchema,
  roleFormSchema, type CriticalRemovalDetail, type RoleDefinition, type RoleFormValues,
} from "../schemas/roleSchema";

const CRITICAL_REMOVAL_CODE = "CRITICAL_CAPABILITY_REMOVAL_REQUIRES_CONFIRMATION";

interface RoleDialogProps {
  role: RoleDefinition | null;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

function defaults(role: RoleDefinition | null): RoleFormValues {
  if (role) {
    return {
      code: role.code, label: role.label, profile: role.profile,
      active: role.active, sortOrder: role.sortOrder, permissions: role.permissions,
    };
  }
  return {
    code: "", label: "", profile: "reception", active: true,
    sortOrder: 10, permissions: ["authenticated"],
  };
}

export function RoleDialog({ role, open, onOpenChange }: RoleDialogProps) {
  const profiles = useRoleProfiles();
  const createRole = useCreateRole();
  const updateRole = useUpdateRole();
  const form = useForm<RoleFormValues>({
    resolver: zodResolver(roleFormSchema),
    defaultValues: defaults(role),
  });
  const { control, formState, handleSubmit, register, setValue, watch } = form;
  const profile = watch("profile");
  const selected = watch("permissions");
  const allowed = profiles.data?.find((item) => item.profile === profile)?.allowedPermissions ?? [];
  const busy = createRole.isPending || updateRole.isPending;
  const [criticalDetail, setCriticalDetail] = useState<CriticalRemovalDetail | null>(null);

  function toggle(capability: Capability, checked: boolean) {
    const next = checked
      ? [...new Set([...selected, capability])]
      : selected.filter((item) => item !== capability);
    setValue("permissions", next, { shouldValidate: true });
  }

  function submitRoleUpdate(values: RoleFormValues, confirmed: boolean) {
    if (!role) return;
    updateRole.mutate(
      {
        code: role.code,
        input: {
          label: values.label, active: values.active,
          permissions: values.permissions, sortOrder: values.sortOrder, confirmed,
        },
      },
      {
        onSuccess: () => {
          setCriticalDetail(null);
          onOpenChange(false);
        },
        onError: (error: Error) => {
          if (error instanceof ApiError && error.code === CRITICAL_REMOVAL_CODE) {
            const parsed = criticalRemovalDetailSchema.safeParse(error.data);
            if (parsed.success) {
              setCriticalDetail(parsed.data);
              return;
            }
          }
          toast.error(error.message);
        },
      },
    );
  }

  const onSubmit = handleSubmit((values) => {
    if (role) {
      submitRoleUpdate(values, false);
      return;
    }
    createRole.mutate(
      {
        code: values.code, label: values.label, profile: values.profile,
        permissions: values.permissions, sortOrder: values.sortOrder,
      },
      { onSuccess: () => onOpenChange(false), onError: (error: Error) => toast.error(error.message) },
    );
  });

  const guard = useDirtyGuard(form, () => onOpenChange(false));

  return (
    <>
      <Dialog open={open} onOpenChange={(next) => (next ? onOpenChange(true) : guard.requestClose())}>
        <DialogContent {...guard.contentProps}>
          <DialogHeader>
            <DialogTitle>{role ? `Edit ${role.label}` : "Add role"}</DialogTitle>
            <DialogDescription>
              Permissions are enforced on the server. The safety profile cannot be changed.
            </DialogDescription>
          </DialogHeader>
          <form onSubmit={onSubmit}>
            <DialogBody>
              <FormErrorBanner mutation={[createRole, updateRole]} />
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1.5">
                  <Label htmlFor="role-code">Code</Label>
                  <Input id="role-code" {...register("code")} disabled={role !== null} />
                  {formState.errors.code && <p className="text-sm text-destructive">{formState.errors.code.message}</p>}
                </div>
                <div className="space-y-1.5">
                  <Label htmlFor="role-label">Label</Label>
                  <Input id="role-label" {...register("label")} />
                  {formState.errors.label && <p className="text-sm text-destructive">{formState.errors.label.message}</p>}
                </div>
              </div>
              <div className="grid gap-4 sm:grid-cols-2">
                <div className="space-y-1.5">
                  <Label>Safety profile</Label>
                  <Controller
                    control={control}
                    name="profile"
                    render={({ field }) => (
                      <Select value={field.value} onValueChange={field.onChange} disabled={role !== null}>
                        <SelectTrigger><SelectValue /></SelectTrigger>
                        <SelectContent>
                          {(profiles.data ?? []).map((item) => (
                            <SelectItem key={item.profile} value={item.profile}>{item.label}</SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    )}
                  />
                </div>
                <div className="space-y-1.5">
                  <Label htmlFor="role-sort">Sort order</Label>
                  <Input id="role-sort" type="number" {...register("sortOrder", { valueAsNumber: true })} />
                  {formState.errors.sortOrder && <p className="text-sm text-destructive">{formState.errors.sortOrder.message}</p>}
                </div>
              </div>
              {role && <RoleActiveToggle control={control} />}
              <div className="space-y-2">
                <Label>Permissions</Label>
                <RolePermissionPicker allowed={allowed} selected={selected} onChange={toggle} />
                {formState.errors.permissions && (
                  <p className="text-sm text-destructive">{formState.errors.permissions.message}</p>
                )}
              </div>
            </DialogBody>
            <DialogFooter>
              <Button type="button" variant="outline" onClick={guard.requestClose}>Cancel</Button>
              <Button type="submit" loading={busy}><Save /> Save role</Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
      {guard.confirm}
      <CriticalCapabilityConfirmDialog
        detail={criticalDetail}
        busy={updateRole.isPending}
        onCancel={() => setCriticalDetail(null)}
        onConfirm={() => submitRoleUpdate(form.getValues(), true)}
      />
    </>
  );
}
