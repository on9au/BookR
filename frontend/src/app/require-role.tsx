import { useSession } from "@/hooks/use-session"
import type { components } from "@/types/api"
import { LoaderCircle } from "lucide-react"
import { Navigate, useLocation } from "react-router"

// Require role (incl auth) route guard.
// Uses session context to check if the user is logged in and is a specific role.
export default function RequireAuth({ children, role }: { children: React.ReactNode, role: components["schemas"]["UserRole"] }) {
  const { user, loading } = useSession()
  const location = useLocation()

  // If loading, just show a cool spinner
  if (loading) {
    return (
      <div className="flex h-screen w-screen items-center justify-center">
        <LoaderCircle className="h-4 w-4 animate-spin" />
      </div>
    )
  }

  // If no user is found, redirect to login.
  if (!user) return <Navigate to="/login" state={{ from: location }} replace />

  // If the user does not have the required role, fake a 404 page.
  // Faking a 404 page is a common practice to avoid leaking information about the existence of routes.
  // Given that students will access this website, we don't want to show them that the route exists.
  if (user.role !== role) return (
    <div className="flex min-h-svh flex-col items-center justify-center gap-6 p-6 md:p-10">
      <div className="flex w-full max-w-sm flex-col gap-6">
        <a href="#" className="flex items-center gap-2 self-center font-medium">
          <div className="text-primary-foreground flex size-8 items-center justify-center rounded-md">
            <img src="/BOOKR_LOGO.png" alt="BookR logo" />
          </div>
          <h4 className="font-bold tracking-tight text-primary">
            BookR
          </h4>
        </a>
        <div className="text-center">
          <h1 className="mb-1">Error 404</h1>
          <p className="mb-1">Not found</p>
          <pre>Error: No route matches URL {window.location.pathname}</pre>
        </div>
      </div>
    </div>
  )

  return <>{children}</>
}
