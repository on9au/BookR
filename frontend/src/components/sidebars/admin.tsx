import { CalendarDays, Clock, Home, MapPin, ReceiptText, Settings } from "lucide-react";
import BaseSidebar from "./base";

// Menu items for the admin sidebar
const items = [
  {
    items: [
      {
        title: "Home",
        url: "/admin/home",
        icon: Home,
      },
    ]
  },
  {
    groupName: "Management",
    items: [
      {
        title: "Bookings",
        url: "/admin/bookings",
        icon: CalendarDays,
      },
      {
        title: "Time Slots",
        url: "/admin/time-slots",
        icon: Clock,
      },
      {
        title: "Rooms",
        url: "/admin/rooms",
        icon: MapPin,
      },
      {
        title: "Conditions",
        url: "/admin/conditions",
        icon: ReceiptText,
      },
      // {
      //   title: "Users",
      //   url: "/admin/users",
      //   icon: User,
      // }
    ]
  },
  {
    groupName: "System",
    items: [
      {
        title: "Settings",
        url: "/admin/settings",
        icon: Settings,
      },
      // {
      //   title: "Logs",
      //   url: "/admin/logs",
      //   icon: Logs,
      // }
    ]
  }
]

// Admin sidebar component
export default function AdminSidebar() {
  const header = (
    <a href="#" className="gap-2">
      <div className="text-sidebar-primary-foreground flex aspect-square size-8 items-center justify-center rounded-lg">
        <img src="/BOOKR_LOGO.png" alt="BookR logo" />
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
