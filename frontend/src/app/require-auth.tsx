import { useSession } from "@/lib/session"
import { LoaderCircle } from "lucide-react"
import { Navigate, useLocation } from "react-router"

// Require authentication route guard.
// Uses session context to check if the user is logged in.
export default function RequireAuth({ children }: { children: React.ReactNode }) {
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

  return <>{children}</>
}
