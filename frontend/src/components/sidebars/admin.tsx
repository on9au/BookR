import { CalendarDays, Home, SquarePlus } from "lucide-react";
import BaseSidebar from "./base";

// Menu items for the admin sidebar
const items = [
  {
    title: "Home",
    url: "/admin/home",
    icon: Home,
  },
  {
    title: "Manage Bookings",
    url: "/admin/bookings",
    icon: CalendarDays,
  },
  {
    title: "Create Blockout",
    url: "/admin/blockouts/new",
    icon: SquarePlus,
  }
]

// Admin sidebar component
export default function AdminSidebar() {
  const header = (
    <a href="#" className="gap-2">
      <div className="text-sidebar-primary-foreground flex aspect-square size-8 items-center justify-center rounded-lg">
        <img src="/MDP_LOGO.png" alt="Logo" />
      </div>
      <div className="flex flex-col gap-0.5 leading-none">
        <span className="font-semibold">BookR</span>
        <span>Admin Panel</span>
      </div>
    </a>
  )

  return (
    <BaseSidebar header={header} items={items} />
  );
}
