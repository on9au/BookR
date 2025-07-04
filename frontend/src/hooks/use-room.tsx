import { $api, queryClient } from "@/lib/api";
import { useRevalidator } from "react-router";
import { toast } from "sonner";

// Delete room hook
export function useDeleteRoom() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("delete", "/admin/rooms/{id}", {
    onSuccess: () => {
      toast.success("Room deleted successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/rooms"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/rooms/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to delete room:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Create room hook
export function useCreateRoom() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/rooms", {
    onSuccess: () => {
      toast.success("Room created successfully.");

      // Clear the booking cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/rooms"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/rooms/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to create room:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
