import { $api, queryClient } from "@/lib/api";
import { useNavigate } from "react-router";
import { toast } from "sonner";

// Create Admin Blockout Hook
export function useCreateBlockout() {
  const navigate = useNavigate();

  return $api.useMutation("post", "/admin/bookings/blockout", {
    onSuccess: () => {
      // Invalidate the bookings cache
      queryClient.invalidateQueries({ queryKey: ["get", "/bookings"] });
      queryClient.invalidateQueries({ queryKey: ["get", "/admin/bookings"] });

      toast.success("Blockout created successfully.");

      // Redirect to the admin bookings page
      navigate("/admin/bookings", { replace: true });
    },
    onError: (err) => {
      console.error("Failed to create blockout:", err);
      toast.error(err?.error ?? "An unexpected error occurred. Please try again later.");
    },
  })
}
