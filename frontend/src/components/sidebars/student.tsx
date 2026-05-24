import { CalendarDays, Home } from "lucide-react";
import BaseSidebar from "./base";

// Menu items for the student sidebar
const items = [
  {
    items: [
      {
        title: "Home",
        url: "/student/home",
        icon: Home,
      },
      {
        title: "Bookings",
        url: "/student/bookings",
        icon: CalendarDays,
      }
    ]
  }
]

// Student sidebar component
export default function StudentSidebar() {
  const header = (
    <a href="#" className="gap-2">
      <div className="text-sidebar-primary-foreground flex aspect-square size-8 items-center justify-center rounded-lg">
        <img src="/BOOKR_LOGO.png" alt="BookR logo" />
      </div>
      <div className="flex flex-col leading-none">
        <span className="font-semibold">BookR</span>
      </div>
    </a>
  )

  return (
    <BaseSidebar header={header} items={items} />
  );
}
