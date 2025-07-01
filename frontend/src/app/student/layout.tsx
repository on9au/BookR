import Header from "@/components/header";
import StudentSidebar from "@/components/sidebars/student";
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar";
import { Outlet } from "react-router";

export default function StudentLayout() {
  return (
    <SidebarProvider>
      <StudentSidebar />
      <SidebarInset>
        <Header />
        <div className="gap-4 p-4 flex flex-1 flex-col">
          <Outlet />
        </div>
      </SidebarInset>
    </SidebarProvider >
  )
}
