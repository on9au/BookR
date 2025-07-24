import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsStudent from "./no-bookings";
import { bookingStudentColumns } from "@/types/columns/bookings-student";
import { DataTableSortedPaginated } from "@/components/ui/data-table-sorted-paginated";
import { useState } from "react";

// Student all bookings table component
// Contains pagination and sorting controls
export default function BookingHistory() {
  const [pageIndex, setPageIndex] = useState(0)
  const [pageSize, setPageSize] = useState(10)

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
    {
      params: {
        query: {
          page: pageIndex,
          limit: pageSize,
        },
      }
    },
  )

  const onPaginationChange = (index: number, size: number) => {
    setPageIndex(index)
    setPageSize(size)
  }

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
        <DataTableSortedPaginated
          columns={bookingStudentColumns}
          data={data}
          pageIndex={pageIndex}
          pageSize={pageSize}
          pageCount={Math.ceil(data.length / pageSize)}
          onPaginationChange={onPaginationChange}
          noResults={NoBookingsStudent()}
        />
      )}
    </>
  )
}
