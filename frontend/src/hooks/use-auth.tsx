import { queryClient, $api, client } from "@/lib/api";
import { useLocation, useNavigate } from "react-router";
import { toast } from "sonner";
import { useSession, type SessionState } from "./use-session";

// Set session
async function updateSession(session: SessionState) {

  try {
    const res = await client.GET("/auth/session");
    session.setUser(res.data); // <-- Set the user in context
  } catch (err) {
    console.error("Failed to fetch session after login", err);
    session.setUser(undefined); // fallback
  }
}

// Login hook
// This also handles redirecting the user to the page they were trying to access before logging in.
export function useLogin() {
  const location = useLocation();
  const navigate = useNavigate();
  const session = useSession();

  // Get the path the user was trying to visit, if any
  const from = location.state?.from?.pathname || "/student/home";

  return $api.useMutation("post", "/auth/login", {
    onSuccess: async () => {
      updateSession(session)

      navigate(from, { replace: true });
    },
    onError: (err) => {
      console.error("Login error", err);

      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  });
}

// Register hook
export function useRegister() {
  const navigate = useNavigate();
  const session = useSession();

  return $api.useMutation("post", "/auth/register", {
    onSuccess: () => {
      updateSession(session)

      navigate("/student/home");
    },
    onError: (err) => {
      console.error("Registration error", err);

      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  });
}

// Logout hook
export function useLogout() {
  const navigate = useNavigate();
  const session = useSession();

  return $api.useMutation("post", "/auth/logout", {
    onSuccess: () => {
      session.setUser(undefined); // Clear the session state

      navigate("/login", { replace: true });

      queryClient.removeQueries(); // removes all cached query data
      queryClient.cancelQueries(); // optional: cancel any in-flight requests
    },
    onError: (err) => {
      console.error("Logout error", err);

      toast.error("An unexpected error occurred. Please try again later.");
    },
  });
}
