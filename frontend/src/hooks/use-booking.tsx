import { $api } from "@/lib/api";
import { useNavigate } from "react-router";
import { toast } from "sonner";

// Create booking from temporary lock hook
export function useCreateBooking() {
  const navigate = useNavigate();

  return $api.useMutation("post", "/bookings", {
    onSuccess: (data) => {
      navigate("/student/bookings/new/completed", { replace: true, state: { complete_booking: data } });
    },
    onError: (err) => {
      console.error("Failed to create booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
