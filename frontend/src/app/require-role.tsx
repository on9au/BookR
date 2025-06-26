import { useSession } from "@/lib/session"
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
      <LoaderCircle className="h-4 w-4 animate-spin" />
    )
  }

  // If no user is found, redirect to login.
  if (!user) return <Navigate to="/login" state={{ from: location }} replace />

  // If the user does not have the required role, redirect to unauthorized page.
  if (user.role !== role) return <Navigate to="/unauthorized" state={{ from: location }} replace />

  return <>{children}</>
}
