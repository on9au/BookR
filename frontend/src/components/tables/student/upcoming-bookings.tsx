import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import { bookingStudentColumns } from "@/types/columns/bookings-student";
import NoBookingsStudent from "./no-bookings";
import { useMemo, useState } from "react";
import { DataTableServerSortedPaginated } from "@/components/ui/data-table-server-sorted-paginated";
import type { SortingState } from "@tanstack/react-table";
import type { components } from "@/types/api";

type SortDir = components["schemas"]["SortDir"]
type BookingSortKey = components["schemas"]["BookingSortKey"]

// Student upcoming bookings table component
// Has a limit of 5 bookings listed in chronological order
export default function UpcomingBookings() {
  const [sorting, setSorting] = useState<SortingState>([]);

  // Build API params
  const apiParams = useMemo(() => {
    const primarySort = sorting[0];
    const sortKey = primarySort ? (primarySort.id as BookingSortKey) : undefined;
    const dir = primarySort ? (primarySort.desc ? "desc" : "asc") : undefined;

    return {
      offset: 0 as const,
      limit: 5 as const,
      with_count: true as const,
      sort: sortKey ?? null,
      dir: (dir as SortDir) ?? null,
      from: new Date().toISOString().split('T')[0] // Only upcoming bookings
    };
  }, [sorting]);

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/bookings",
    {
      params: {
        query: apiParams
      }
    },
  )

  // Toast on error
  if (error) {
    console.error("Error fetching bookings:", error);

    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
  }

  const onPaginationChange = () => { }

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
          pageIndex={0}
          pageSize={0}
          pageCount={Math.ceil(data.total / 5)}
          onPaginationChange={onPaginationChange}
          sorting={sorting}
          onSortingChange={(updater) => {
            setSorting(typeof updater === "function" ? updater(sorting) : updater);
          }}

          disablePagination={true}

          noResults={NoBookingsStudent()}
        />
      )}
    </>
  )
}
