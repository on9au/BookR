import { $api } from "@/lib/api";
import { useNavigate } from "react-router";
import { toast } from "sonner";

// Create temporary lock hook
// for given date, time, and room
//
// Note:
// This will also cache the temporary lock data in the navigation state.
// Will be saved in `state.lock` when navigating to the booking page.
export function useCreateTempLock() {
  const navigate = useNavigate();

  return $api.useMutation("post", "/temporary-locks", {
    onSuccess: (data) => {
      toast.success("Temporary lock created successfully.");

      // Navigate to the booking page with the lock ID
      navigate(`/student/bookings/new/${data.id}`, { state: { lock: data } });
    },
    onError: (err) => {
      console.error("Failed to create temporary lock:", err);

      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");

      navigate("/student/bookings/new"); // fallback navigation
    },
  })
}
