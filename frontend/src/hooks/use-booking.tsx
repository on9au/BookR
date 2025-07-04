import { $api, queryClient } from "@/lib/api";
import { useNavigate, useRevalidator } from "react-router";
import { toast } from "sonner";

// Create booking from temporary lock hook
export function useCreateBooking() {
  const navigate = useNavigate();

  return $api.useMutation("post", "/bookings", {
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });

      navigate("/student/bookings/new/completed", { replace: true, state: { complete_booking: data } });
    },
    onError: (err) => {
      console.error("Failed to create booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Cancel booking hook
export function useCancelBooking() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/bookings/{booking_id}/cancel", {
    onSuccess: () => {
      toast.success("Booking cancelled successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings/{booking_id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to cancel booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Force cancel booking hook
export function useForceCancelBooking() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/bookings/{booking_id}/force-cancel", {
    onSuccess: () => {
      toast.success("Booking forcibly cancelled successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings/{booking_id}"] });

      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings/{booking_id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to forcibly cancel booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Approve booking hook
export function useApproveBooking() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/bookings/{booking_id}/approve", {
    onSuccess: () => {
      toast.success("Booking approved successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings/{booking_id}"] });

      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings/{booking_id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to approve booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Reject booking hook
export function useRejectBooking() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/bookings/{booking_id}/reject", {
    onSuccess: () => {
      toast.success("Booking rejected successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings/{booking_id}"] });

      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings/{booking_id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to approve booking:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
