import { queryClient, $api } from "@/lib/api";
import { useLocation, useNavigate } from "react-router";
import { toast } from "sonner";

// Login hook
// This also handles redirecting the user to the page they were trying to access before logging in.
export function useLogin() {
  const location = useLocation();
  const navigate = useNavigate();

  // Get the path the user was trying to visit, if any
  const from = location.state?.from?.pathname || "/student/home";

  return $api.useMutation("post", "/auth/login", {
    onSuccess: () => {
      // Immediately set cached session to undefined
      queryClient.setQueryData(["get", "/auth/session"], undefined);

      // Then invalidate to ensure eventual re-fetch (e.g. if user logs in again)
      queryClient.invalidateQueries({ queryKey: ["get", "/auth/session"] });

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

  return $api.useMutation("post", "/auth/register", {
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["get", "/auth/session"] });
      navigate("/student/home"); // or wherever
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

  return $api.useMutation("post", "/auth/logout", {
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["get", "/auth/session"] });
      navigate("/login", { replace: true });
    },
    onError: (err) => {
      console.error("Logout error", err);

      toast.error("An unexpected error occurred. Please try again later.");
    },
  });
}
