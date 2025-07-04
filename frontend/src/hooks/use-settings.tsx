import { $api, queryClient } from "@/lib/api";
import { useRevalidator } from "react-router";
import { toast } from "sonner";

// Update settings hook
export function useUpdateSettings() {
  const { revalidate } = useRevalidator();

  return $api.useMutation("put", "/admin/settings", {
    onSuccess: () => {
      toast.success("Settings updated successfully.");

      // Clear the settings cache
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/settings"] });

      revalidate();
    },
    onError: (err) => {
      console.error("Failed to update settings:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })

}
