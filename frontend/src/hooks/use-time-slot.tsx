import { $api, queryClient } from "@/lib/api";
import { useRevalidator } from "react-router";
import { toast } from "sonner";

// Delete time slot hook
export function useDeleteTimeSlot() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("delete", "/admin/time-slots/{id}", {
    onSuccess: () => {
      toast.success("Time slot deleted successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to delete time slot:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Create time slot hook
export function useCreateTimeSlot() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/time-slots", {
    onSuccess: () => {
      toast.success("Time slot created successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to create time slot:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Change time slot bookable status hook
export function useChangeTimeSlotBookable() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("patch", "/admin/time-slots/{id}/student-bookable", {
    onSuccess: () => {
      toast.success("Time slot bookable status updated successfully.");
      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/time-slots/{id}"] });
      revalidate();
    },
    onError: (err) => {
      console.error("Failed to update time slot bookable status:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
