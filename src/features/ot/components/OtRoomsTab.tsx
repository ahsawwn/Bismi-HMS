import { zodResolver } from "@hookform/resolvers/zod";
import { DoorOpen, Plus } from "lucide-react";
import { Controller, useForm } from "react-hook-form";
import { toast } from "sonner";

import { EmptyState } from "@/shared/components/layout/EmptyState";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent } from "@/shared/components/ui/card";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Skeleton } from "@/shared/components/ui/skeleton";
import { StatusBadge } from "@/shared/components/ui/status-badge";
import { useOtRooms } from "../hooks/useOt";
import { useSaveRoom } from "../hooks/useOtMutations";
import { titleCase } from "../lib/ot";
import { roomFormSchema, type RoomForm } from "../schemas/otForms";
import { ROOM_TYPES, type OtRoom } from "../schemas/otSchema";

function RoomRow({ room }: { room: OtRoom | null }) {
  const save = useSaveRoom();
  const form = useForm<RoomForm>({
    resolver: zodResolver(roomFormSchema),
    defaultValues: { name: room?.name ?? "", roomType: (room?.roomType as RoomForm["roomType"]) ?? "major", notes: room?.notes ?? "" },
  });
  const submit = (active: boolean) => form.handleSubmit((input) =>
    save.mutate({ id: room?.id ?? null, input, active }, {
      onSuccess: () => { toast.success(room ? "Room saved" : "Room added"); if (!room) form.reset(); },
      onError: (error) => toast.error(error.message),
    }))();

  return (
    <div className="grid items-end gap-2 sm:grid-cols-[1fr_10rem_1fr_auto]">
      <div className="grid gap-1.5">
        <Label htmlFor={`room-${room?.id ?? "new"}`}>Name</Label>
        <Input id={`room-${room?.id ?? "new"}`} placeholder="OT-1" {...form.register("name")} />
      </div>
      <Controller control={form.control} name="roomType" render={({ field }) => (
        <Select value={field.value} onValueChange={field.onChange}>
          <SelectTrigger aria-label="Room type" className="w-full"><SelectValue /></SelectTrigger>
          <SelectContent>{ROOM_TYPES.map((t) => <SelectItem key={t} value={t}>{titleCase(t)}</SelectItem>)}</SelectContent>
        </Select>
      )} />
      <Input aria-label="Notes" placeholder="Notes" {...form.register("notes")} />
      <div className="flex items-center gap-2">
        {room && <StatusBadge status={room.active ? "active" : "inactive"} />}
        {room ? (
          <>
            <Button size="sm" variant="outline" loading={save.isPending} onClick={() => submit(room.active)}>Save</Button>
            <Button size="sm" variant="outline" onClick={() => submit(!room.active)}>{room.active ? "Deactivate" : "Reactivate"}</Button>
          </>
        ) : (
          <Button size="sm" loading={save.isPending} onClick={() => submit(true)}><Plus /> Add room</Button>
        )}
      </div>
    </div>
  );
}

/** Admin: OT rooms. Rooms with bookings are deactivated, never deleted. */
export function OtRoomsTab() {
  const rooms = useOtRooms(true);
  return (
    <Card>
      <CardContent className="space-y-4 pt-6">
        {rooms.isPending && <Skeleton className="h-24" />}
        {rooms.data?.length === 0 && <EmptyState icon={DoorOpen} title="No OT rooms" description="Add OT-1, Minor OT and so on below." />}
        {rooms.data?.map((room) => <RoomRow key={`${room.id}-${room.active}`} room={room} />)}
        <div className="border-t pt-4"><RoomRow key={rooms.dataUpdatedAt} room={null} /></div>
      </CardContent>
    </Card>
  );
}
