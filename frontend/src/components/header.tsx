// Header component for the dashboard.

import DynamicBreadcrumb from "./breadcrumb";
import { Separator } from "./ui/separator";
import { SidebarTrigger } from "./ui/sidebar";

// Contains breadcrumbs and sidebar toggle button.
export default function Header() {
  return (
    <header className="z-50 bg-background flex h-16 sticky top-0 shrink-0 items-center gap-2 border-b transition-[width,height] ease-linear group-has-[[data-collapsible=icon]]/sidebar-wrapper:h-12">
      <div className="flex items-center gap-2 px-4 h-full">
        <SidebarTrigger className="-ml-1" />
        <div className="h-1/4">
          <Separator orientation="vertical" className="mr-2 h-4" />
        </div>
        <DynamicBreadcrumb />
      </div>
    </header>
  )
}
