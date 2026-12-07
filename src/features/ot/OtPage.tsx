import { useState } from "react";
import { Plus } from "lucide-react";
import { useNavigate, useParams } from "react-router-dom";

import { PageContainer } from "@/shared/components/layout/PageContainer";
import { PageHeader } from "@/shared/components/layout/PageHeader";
import { Button } from "@/shared/components/ui/button";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import { OtCalendarTab } from "./components/OtCalendarTab";
import { OtDashboardTab } from "./components/OtDashboardTab";
import { OtDisabledNotice } from "./components/OtDisabledNotice";
import { OtRoomsTab } from "./components/OtRoomsTab";
import { ScheduleSurgeryDialog } from "./components/ScheduleSurgeryDialog";
import { useOtAccess } from "./hooks/useOtAccess";

const TABS = ["dashboard", "schedule", "rooms"];

/** Surgery / OT: today's theatre board, the week schedule and (admin) OT rooms. */
export default function OtPage() {
  const navigate = useNavigate();
  const access = useOtAccess();
  const { tab: param } = useParams();
  const tab = param && TABS.includes(param) ? param : "dashboard";
  const [booking, setBooking] = useState(false);
  const setTab = (next: string) => void navigate(next === "dashboard" ? "/ot" : `/ot/${next}`, { replace: true });

  return (
    <PageContainer max="full">
      <PageHeader
        title="Surgery / OT"
        description="Theatre schedule, WHO surgical safety checklist, operative notes and post-op follow-up."
        action={access.canSchedule && <Button onClick={() => setBooking(true)}><Plus /> Schedule surgery</Button>}
      />
      <OtDisabledNotice />
      <Tabs value={tab} onValueChange={setTab}>
        <TabsList>
          <TabsTrigger value="dashboard">Today</TabsTrigger>
          <TabsTrigger value="schedule">Week schedule</TabsTrigger>
          {access.isAdmin && <TabsTrigger value="rooms">OT rooms</TabsTrigger>}
        </TabsList>
        <TabsContent value="dashboard"><OtDashboardTab /></TabsContent>
        <TabsContent value="schedule"><OtCalendarTab /></TabsContent>
        {access.isAdmin && <TabsContent value="rooms"><OtRoomsTab /></TabsContent>}
      </Tabs>
      {booking && <ScheduleSurgeryDialog onClose={() => setBooking(false)} />}
    </PageContainer>
  );
}
