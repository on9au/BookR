import type { BreadcrumbHandle } from "@/types/route-handle";
import { useEffect } from "react";
import { Outlet, useMatches } from "react-router";
import { Toaster } from "sonner";

// Root layout component for the application
// Also contains the logic for setting the document title based on the current route
export default function RootLayout() {
  const matches = useMatches();

  // Filter out routes that do not have a breadcrumb
  const titles = matches.filter((match) => {
    const handle = match.handle as BreadcrumbHandle | undefined;

    return handle && handle.title;
  })

  // Get the last title from the filtered matches
  const pageTitle = titles.length > 0 ? (titles[titles.length - 1].handle as BreadcrumbHandle).title : null;

  // Set the document title if a title is found
  useEffect(() => {
    let baseTitle = "BookR";

    // Only append the page title if it exists
    // Otherwise just use base title
    if (baseTitle) {
      baseTitle = `${pageTitle} - ${baseTitle}`;
    }

    document.title = baseTitle;
  }, [pageTitle]);

  return (
    <div className="font-sans antialiased">
      <Toaster richColors />
      <Outlet />
    </div>
  );
}
