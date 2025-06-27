import { useMatches, useNavigate } from "react-router";
import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator } from "./ui/breadcrumb";

// Breadcrumb handle type definition
type BreadcrumbHandle = {
  breadcrumb: string
}

// Dynamic breadcrumb component for navigation
// Interacts with react-router to display breadcrumbs based on the current route
// Routes have a `handle` property with a `breadcrumb` key
export default function DynamicBreadcrumb() {
  const matches = useMatches();
  const navigate = useNavigate();

  // Filter out routes that do not have a breadcrumb
  const breadcrumbs = matches.filter((match) => {
    const handle = match.handle as BreadcrumbHandle | undefined;

    return handle && handle.breadcrumb;
  })

  return (
    <Breadcrumb>
      <BreadcrumbList>
        {breadcrumbs.map((match, index) => {
          const isLast = index === breadcrumbs.length - 1
          const label = (match.handle as BreadcrumbHandle).breadcrumb
          const to = match.pathname

          return (
            <>
              {index > 0 && <BreadcrumbSeparator className="hidden md:block" />}
              <BreadcrumbItem className="hidden md:block">
                {isLast ? (
                  <BreadcrumbPage className="font-medium">{label}</BreadcrumbPage>
                ) : (
                  <BreadcrumbLink href={to} onClick={(e) => {
                    e.preventDefault();

                    navigate(to);
                  }}>
                    {label}
                  </BreadcrumbLink>
                )}
              </BreadcrumbItem>
            </>
          )
        })}
      </BreadcrumbList>
    </Breadcrumb>
  )
}
