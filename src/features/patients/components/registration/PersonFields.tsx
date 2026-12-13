import { Controller, useFormContext } from "react-hook-form";

import { NameSuggestionStrip } from "@/features/catalog/components/NameSuggestionStrip";
import { Button } from "@/shared/components/ui/button";
import { ControlledDatePicker } from "@/shared/components/ui/controlled-date-picker";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { RadioGroup, RadioGroupItem } from "@/shared/components/ui/radio-group";
import { Textarea } from "@/shared/components/ui/textarea";
import { formatMobile, titleCase } from "../../lib/identity";
import type { PatientFormValues } from "../../schemas/patientFormSchema";
import { GENDERS } from "../../schemas/patientSchema";
import { Field } from "./Field";

/** Name, phone, gender, age and address; shared by registering and editing. */
export function PersonFields({ isNew }: { isNew: boolean }) {
  const { control, register, setValue, watch, formState } = useFormContext<PatientFormValues>();
  const { errors } = formState;
  const byAge = watch("ageMode") === "age";

  return (
    <>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field label="Name" htmlFor="patient-name" required error={errors.name?.message}>
          <Controller
            control={control}
            name="name"
            render={({ field }) => (
              <div className="relative">
                <Input
                  {...field}
                  id="patient-name"
                  maxLength={100}
                  autoComplete="off"
                  placeholder="e.g. Ayesha Khan"
                  aria-invalid={Boolean(errors.name)}
                  onBlur={() => {
                    if (isNew && field.value.trim()) field.onChange(titleCase(field.value));
                    field.onBlur();
                  }}
                />
                {isNew && (
                  <NameSuggestionStrip value={field.value} gender={watch("gender")} onPick={field.onChange} />
                )}
              </div>
            )}
          />
        </Field>
        <Field label="Phone" htmlFor="patient-phone" error={errors.phone?.message}>
          <Controller
            control={control}
            name="phone"
            render={({ field }) => (
              <Input
                {...field}
                id="patient-phone"
                inputMode="tel"
                autoComplete="off"
                className="tabular"
                placeholder="0300-1234567"
                aria-invalid={Boolean(errors.phone)}
                onChange={(event) => field.onChange(formatMobile(event.target.value))}
              />
            )}
          />
        </Field>
        <Field label="Gender" required={isNew} error={errors.gender?.message}>
          <Controller
            control={control}
            name="gender"
            render={({ field }) => (
              <RadioGroup
                value={field.value}
                onValueChange={field.onChange}
                className="flex h-9 flex-wrap items-center gap-4"
                aria-label="Gender"
              >
                {GENDERS.map((gender) => (
                  <div key={gender} className="flex items-center gap-2">
                    <RadioGroupItem value={gender} id={`patient-gender-${gender}`} />
                    <Label htmlFor={`patient-gender-${gender}`} className="font-normal capitalize">
                      {gender}
                    </Label>
                  </div>
                ))}
              </RadioGroup>
            )}
          />
        </Field>
        <Field
          label={byAge ? "Age (years)" : "Date of birth"}
          htmlFor={byAge ? "patient-age" : "patient-dob"}
          required={isNew}
          error={byAge ? errors.age?.message : errors.dateOfBirth?.message}
        >
          <div className="flex items-center gap-2">
            {byAge ? (
              <Input
                id="patient-age"
                inputMode="numeric"
                maxLength={3}
                className="tabular w-20"
                aria-invalid={Boolean(errors.age)}
                {...register("age")}
              />
            ) : (
              <ControlledDatePicker
                id="patient-dob"
                control={control}
                name="dateOfBirth"
                maxDate="today"
                yearDropdown
                clearable
              />
            )}
            <Button
              type="button"
              size="sm"
              variant="link"
              className="px-1"
              onClick={() => setValue("ageMode", byAge ? "dob" : "age", { shouldDirty: true })}
            >
              {byAge ? "Use date of birth" : "Use age"}
            </Button>
          </div>
        </Field>
      </div>
      <Field label="Address (optional)" htmlFor="patient-address" error={errors.address?.message}>
        <Textarea id="patient-address" rows={2} maxLength={500} {...register("address")} />
      </Field>
    </>
  );
}
