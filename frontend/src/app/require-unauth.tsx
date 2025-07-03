import { useSession } from "@/hooks/use-session"
import { LoaderCircle } from "lucide-react"
import { Navigate } from "react-router"

// Require no authentication route guard.
// Uses session context to check if the user is logged out.
export default function RequireNoAuth({ children }: { children: React.ReactNode }) {
  const { user, loading } = useSession()

  // If loading, just show a cool spinner
  if (loading) {
    return (
      <div className="flex h-screen w-screen items-center justify-center">
        <LoaderCircle className="h-4 w-4 animate-spin" />
      </div>
    )
  }

  // If user is found, redirect to student or admin dashboard depending on role.
  if (user) {
    if (user.role === "Student") {
      return <Navigate to="/student/home" />
    } else if (user.role === "Admin") {
      return <Navigate to="/admin/home" />
    }
  }

  return <>{children}</>
}
