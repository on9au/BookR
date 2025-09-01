import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { bookingAdminColumns } from "@/types/columns/bookings-admin";
import NoBookingsAdmin from "./no-bookings";
import { DataTableSortedPaginated } from "@/components/ui/data-table-sorted-paginated";
import { useState } from "react";

// Admin upcoming bookings table component
export default function PendingBookings() {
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
          status: "pending",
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
          headers={["Date", "User", "Time", "Room", "Status", "Created At", "Updated At", "Actions"]}
        />
      ) : error ? (
        <div className="text-red-500 text-center">
          Error loading bookings: {error?.error || "An unexpected error occurred."}
        </div>
      ) : (
        <DataTableSortedPaginated
          columns={bookingAdminColumns(false)}
          data={data.items}
          pageIndex={pageIndex}
          pageSize={pageSize}
          pageCount={Math.ceil(data.total / pageSize)}
          onPaginationChange={onPaginationChange}

          noResults={NoBookingsAdmin()}
        />
      )}
    </>
  )
}
