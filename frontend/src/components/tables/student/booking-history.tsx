import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsStudent from "./no-bookings";
import { bookingStudentColumns } from "@/types/columns/bookings-student";
import { useMemo, useState } from "react";
import type { SortingState } from "@tanstack/react-table";
import { DataTableServerSortedPaginated } from "@/components/ui/data-table-server-sorted-paginated";
import type { components } from "@/types/api";

type SortDir = components["schemas"]["SortDir"]
type BookingSortKey = components["schemas"]["BookingSortKey"]

// Student all bookings table component
// Contains pagination and sorting controls
export default function BookingHistory() {
  const [pageIndex, setPageIndex] = useState(0)
  const [pageSize, setPageSize] = useState(10)
  const [sorting, setSorting] = useState<SortingState>([]);

  // Build API params
  const apiParams = useMemo(() => {
    const primarySort = sorting[0];
    const sortKey = primarySort ? (primarySort.id as BookingSortKey) : undefined;
    const dir = primarySort ? (primarySort.desc ? "desc" : "asc") : undefined;

    return {
      offset: pageIndex,
      limit: pageSize,
      with_count: true as const,
      sort: sortKey ?? null,
      dir: (dir as SortDir) ?? null,
    };
  }, [pageIndex, pageSize, sorting]);

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
    {
      params: {
        query: apiParams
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
        <DataTableServerSortedPaginated
          columns={bookingStudentColumns}
          data={data.items}
          pageIndex={pageIndex}
          pageSize={pageSize}
          pageCount={Math.ceil(data.total / pageSize)}
          onPaginationChange={onPaginationChange}
          sorting={sorting}
          onSortingChange={(updater) => {
            setPageIndex(0); // reset to first page when sort changes
            setSorting(typeof updater === "function" ? updater(sorting) : updater);
          }}

          noResults={NoBookingsStudent()}
        />
      )}
    </>
  )
}
