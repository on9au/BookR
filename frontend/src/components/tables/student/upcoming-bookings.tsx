import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { bookingStudentColumns } from "@/types/columns/bookings-student";
import NoBookingsStudent from "./no-bookings";
import { DataTableSorted } from "@/components/ui/data-table-sorted";

// Student upcoming bookings table component
// Has a limit of 5 bookings listed in chronological order
export default function UpcomingBookings() {
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
    {
      params: {
        query: {
          limit: 5, // Limit to 5 bookings
        }
      }
    }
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
        <DataTableSorted columns={bookingStudentColumns} data={data} noResults={NoBookingsStudent()} />
      )}
    </>
  )
}
