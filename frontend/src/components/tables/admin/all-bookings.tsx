import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsAdmin from "./no-bookings";
import { bookingAdminColumns } from "@/types/columns/bookings-admin";
import { useState } from "react";
import { DataTableSortedPaginated } from "@/components/ui/data-table-sorted-paginated";

// Admin all bookings table component
// Contains pagination and sorting controls
export default function AllBookings() {
  const [pageIndex, setPageIndex] = useState(0)
  const [pageSize, setPageSize] = useState(10)

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/bookings",
    {
      params: {
        query: {
          page: pageIndex,
          limit: pageSize,
        },
      }
    },
  )

  console.log("pagination", pageIndex, pageSize)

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
          headers={["Date", "User", "Time", "Room", "Status", "Created At", "Updated At", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading bookings: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        <DataTableSortedPaginated
          columns={bookingAdminColumns}
          data={data}
          pageIndex={pageIndex}
          pageSize={pageSize}
          pageCount={Math.ceil(data.length / pageSize)}
          onPaginationChange={onPaginationChange}

          noResults={NoBookingsAdmin()}
        />
      )}
    </>
  )
}
