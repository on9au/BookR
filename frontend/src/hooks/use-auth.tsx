import { queryClient, $api } from "@/lib/api";
import { useNavigate } from "react-router";
import { toast } from "sonner";

// Login hook
export function useLogin() {
  const navigate = useNavigate();

  return $api.useMutation("post", "/auth/login", {
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["get", "/auth/session"] });
      navigate("/student/dashboard"); // or wherever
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
      navigate("/student/dashboard"); // or wherever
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
      navigate("/login");
    },
    onError: (err) => {
      console.error("Logout error", err);

      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  });
}
