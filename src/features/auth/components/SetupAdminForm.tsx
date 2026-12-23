import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";

import { Button } from "@/shared/components/ui/button";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { FormMessage } from "@/shared/components/ui/form";
import { PasswordInput } from "./PasswordInput";
import { setupAdminFormSchema, type SetupAdminFormValues } from "../schemas/authSchema";

interface SetupAdminFormProps {
  pending: boolean;
  onSubmit: (values: SetupAdminFormValues) => void;
}

/** Setup wizard step 1: the first administrator account. */
export function SetupAdminForm({ pending, onSubmit }: SetupAdminFormProps) {
  const form = useForm<SetupAdminFormValues>({
    resolver: zodResolver(setupAdminFormSchema),
    defaultValues: { username: "", fullName: "", password: "", confirmPassword: "" },
  });
  const { register, formState } = form;

  return (
    <form onSubmit={form.handleSubmit(onSubmit)} className="space-y-4">
      <div className="space-y-2">
        <Label htmlFor="setup-username">Username</Label>
        <Input id="setup-username" autoComplete="username" autoFocus className="h-12" {...register("username")} />
        {formState.errors.username && <FormMessage>{formState.errors.username.message}</FormMessage>}
      </div>
      <div className="space-y-2">
        <Label htmlFor="setup-name">Full name</Label>
        <Input id="setup-name" autoComplete="name" className="h-12" {...register("fullName")} />
        {formState.errors.fullName && <FormMessage>{formState.errors.fullName.message}</FormMessage>}
      </div>
      <div className="space-y-2">
        <Label htmlFor="setup-password">Password (min. 8 characters)</Label>
        <PasswordInput id="setup-password" autoComplete="new-password" {...register("password")} />
        {formState.errors.password && <FormMessage>{formState.errors.password.message}</FormMessage>}
      </div>
      <div className="space-y-2">
        <Label htmlFor="setup-confirm">Confirm password</Label>
        <PasswordInput id="setup-confirm" autoComplete="new-password" {...register("confirmPassword")} />
        {formState.errors.confirmPassword && (
          <FormMessage>{formState.errors.confirmPassword.message}</FormMessage>
        )}
      </div>
      <Button type="submit" className="h-12 w-full text-base" loading={pending}>
        {pending ? "Creating…" : "Create administrator"}
      </Button>
    </form>
  );
}
