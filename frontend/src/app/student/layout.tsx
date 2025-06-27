import Header from "@/components/header";
import StudentSidebar from "@/components/student-sidebar";
import { SidebarInset, SidebarProvider } from "@/components/ui/sidebar";
import { Outlet } from "react-router";

export default function StudentLayout() {
  return (
    <SidebarProvider>
      <StudentSidebar />
      <SidebarInset>
        <Header />
        <Outlet />
      </SidebarInset>
    </SidebarProvider >
  )
}
