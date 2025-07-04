import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { bookingAdminColumns } from "@/types/columns/bookings-admin";
import NoBookingsAdmin from "./no-bookings";
import { DataTableSorted } from "@/components/ui/data-table-sorted";

// Admin upcoming bookings table component
export default function PendingBookings() {
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/bookings",
  )

  // Toast on error
  if (error) {
    console.error("Error fetching bookings:", error);

    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
  }

  return (
    <>
      {isLoading || !data ? (
        <TableSkeleton
          rows={5}
          headers={["Date", "User", "Time", "Room", "Status", "Created At", "Updated At", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading bookings: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        <DataTableSorted columns={bookingAdminColumns} data={data} noResults={NoBookingsAdmin()} />
      )}
    </>
  )
}
