import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsStudent from "./no-bookings";
import { bookingStudentColumns } from "@/types/columns/bookings-student";
import { DataTableSorted } from "@/components/ui/data-table-sorted";

// Student all bookings table component
// Contains pagination and sorting controls
// TODO: actually implement pagination and sorting
export default function BookingHistory() {
  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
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
