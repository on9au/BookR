import { $api, queryClient } from "@/lib/api";
import { useRevalidator } from "react-router";
import { toast } from "sonner";

// Delete condition hook
export function useDeleteCondition() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("delete", "/admin/conditions/{id}", {
    onSuccess: () => {
      toast.success("Condition deleted successfully.");

      // Clear the conditions cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to delete condition:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Create condition hook
export function useCreateCondition() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/conditions", {
    onSuccess: () => {
      toast.success("Condition created successfully.");

      // Clear the conditions cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to create condition:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Move up condition hook
export function useMoveConditionUp() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/conditions/{id}/up", {
    onSuccess: () => {
      toast.success("Condition moved up successfully.");

      // Clear the conditions cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to move up condition:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}

// Move down condition hook
export function useMoveConditionDown() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("post", "/admin/conditions/{id}/down", {
    onSuccess: () => {
      toast.success("Condition moved down successfully.");

      // Clear the conditions cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/conditions/{id}"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to move down condition:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
