import { Plus } from "lucide-react";
import { useMemo, useState } from "react";

import { useAuth } from "@/features/auth/providers/AuthProvider";
import { ReasonDialog } from "@/features/payments/components/ReasonDialog";
import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/shared/components/ui/select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { CreateTaskDialog } from "./components/CreateTaskDialog";
import { ReassignTaskDialog } from "./components/ReassignTaskDialog";
import { TaskDetailDialog } from "./components/TaskDetailDialog";
import { TaskTable } from "./components/TaskTable";
import { useAllTasks, useCancelTask, useMyTasks } from "./hooks/useTasks";
import { roleLabel } from "./lib/taskLabels";
import type { StaffTask } from "./schemas/taskSchema";

const ROLE_FILTERS = ["all", "nurse", "cleaner", "lab", "reception"];

/** `/tasks` (admin, doctor, reception): tasks I sent or hold; admins see every task. */
export default function TasksPage() {
  const { user } = useAuth();
  const isAdmin = user?.role === "admin";
  const [role, setRole] = useState("all");
  const mine = useMyTasks();
  const every = useAllTasks("all", role, isAdmin);
  const cancel = useCancelTask();
  const [creating, setCreating] = useState(false);
  const [viewing, setViewing] = useState<number | null>(null);
  const [cancelling, setCancelling] = useState<StaffTask | null>(null);
  const [reassigning, setReassigning] = useState<StaffTask | null>(null);
  const myRows = useMemo(() => {
    const seen = new Set<number>();
    return [...(mine.data?.mine ?? []), ...(mine.data?.created ?? [])].filter((task) => !seen.has(task.id) && seen.add(task.id));
  }, [mine.data]);
  const handlers = { onOpen: (task: StaffTask) => setViewing(task.id), onCancel: setCancelling, onReassign: setReassigning };

  return (
    <PageContainer max="wide">
      <PageHeader
        title="Tasks"
        description="Send work to a person, a role or a group. The first to accept on their phone takes it."
        action={<Button onClick={() => setCreating(true)}><Plus /> Create task</Button>}
      />
      <Tabs defaultValue="mine">
        <TabsList>
          <TabsTrigger value="mine">My tasks</TabsTrigger>
          {isAdmin && <TabsTrigger value="all">All tasks</TabsTrigger>}
        </TabsList>
        <TabsContent value="mine" className="mt-4">
          {mine.isError && <p className="text-sm text-destructive">Could not load tasks: {mine.error.message}</p>}
          <TaskTable rows={myRows} isLoading={mine.isPending} {...handlers} />
        </TabsContent>
        {isAdmin && (
          <TabsContent value="all" className="mt-4 space-y-3">
            <Select value={role} onValueChange={setRole}>
              <SelectTrigger className="w-56" aria-label="Target role"><SelectValue /></SelectTrigger>
              <SelectContent>
                {ROLE_FILTERS.map((value) => (
                  <SelectItem key={value} value={value}>{value === "all" ? "Every target" : roleLabel(value)}</SelectItem>
                ))}
              </SelectContent>
            </Select>
            {every.isError && <p className="text-sm text-destructive">Could not load tasks: {every.error.message}</p>}
            <TaskTable rows={every.data ?? []} isLoading={every.isPending} {...handlers} />
          </TabsContent>
        )}
      </Tabs>
      {creating && <CreateTaskDialog onClose={() => setCreating(false)} />}
      {viewing !== null && <TaskDetailDialog taskId={viewing} onClose={() => setViewing(null)} />}
      {reassigning && <ReassignTaskDialog task={reassigning} onClose={() => setReassigning(null)} />}
      {cancelling && (
        <ReasonDialog
          title={`Cancel “${cancelling.title}”`}
          description="Whoever holds it, or everyone it was offered to, is told it was cancelled."
          confirmLabel="Cancel task"
          pending={cancel.isPending}
          onConfirm={(reason) => cancel.mutate({ id: cancelling.id, reason }, { onSuccess: () => setCancelling(null) })}
          onClose={() => setCancelling(null)}
        />
      )}
    </PageContainer>
  );
}
