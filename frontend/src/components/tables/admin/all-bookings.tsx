import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsAdmin from "./no-bookings";
import { bookingAdminColumns } from "@/types/columns/bookings-admin";
import { DataTableSorted } from "@/components/ui/data-table-sorted";

// Admin all bookings table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function AllBookings() {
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
          headers={["Date", "Time", "Room", "Status", "Actions"]}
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
