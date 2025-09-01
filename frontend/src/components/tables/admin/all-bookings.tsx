import { $api } from "@/lib/api";
import { toast } from "sonner";
import TableSkeleton from "../table-skeleton";
import NoBookingsAdmin from "./no-bookings";
import { bookingAdminColumns } from "@/types/columns/bookings-admin";
import { useMemo, useState } from "react";
import type { SortingState } from "@tanstack/react-table";
import { Input } from "@/components/ui/input";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { DatePicker } from "@/components/ui/date-picker";
import { Button } from "@/components/ui/button";
import { addDays, format } from "date-fns";
import type { DateRange } from "react-day-picker";
import type { components } from "@/types/api";
import { DataTableServerSortedPaginated } from "@/components/ui/data-table-server-sorted-paginated";

type BookingStatus = components["schemas"]["BookingStatus"]
type SortDir = components["schemas"]["SortDir"]
type BookingSortKey = components["schemas"]["BookingSortKey"]

// Admin all bookings table component
// Contains pagination and sorting controls
export default function AllBookings() {
  const [pageIndex, setPageIndex] = useState(0)
  const [pageSize, setPageSize] = useState(10)
  const [sorting, setSorting] = useState<SortingState>([]);

  // Filters (extend as needed)
  const [status, setStatus] = useState<string | null>(null);
  const [searchUser, setSearchUser] = useState("");
  const [range, setRange] = useState<DateRange | undefined>({
    from: addDays(new Date(), -14),
    to: new Date(),
  });

  // Build API params
  const apiParams = useMemo(() => {
    const primarySort = sorting[0];
    const sortKey = primarySort ? (primarySort.id as BookingSortKey) : undefined;
    const dir = primarySort ? (primarySort.desc ? "desc" : "asc") : undefined;

    return {
      offset: pageIndex,
      userId: searchUser || null,
      limit: pageSize,
      with_count: true as const,
      sort: sortKey ?? null,
      dir: (dir as SortDir) ?? null,
      status: (status as BookingStatus) ?? null,
      date_from: range?.from ? format(range.from, "yyyy-MM-dd") : null,
      date_to: range?.to ? format(range.to, "yyyy-MM-dd") : null,
    };
  }, [pageIndex, pageSize, sorting, status, searchUser, range]);

  const { data, error, isLoading } = $api.useQuery(
    "get",
    "/admin/bookings",
    {
      params: {
        query: apiParams
      }
    },
  )

  console.log("pagination", pageIndex, pageSize)

  // Toast on error
  if (error) {
    console.error("Error fetching bookings:", error);
    toast.error(error?.error ?? "An unexpected error occurred. Please try again later.");
  }

  const onPaginationChange = (index: number, size: number) => {
    setPageIndex(index);
    setPageSize(size);
  };

  const resetFilters = () => {
    setStatus(null);
    setSearchUser("");
    setRange(undefined);
  };

  return (
    <>
      {/* Toolbar */}
      <div className="mb-4 flex flex-wrap gap-2 items-center">
        <Input
          placeholder="Search by User ID"
          value={searchUser}
          onChange={(e) => { setPageIndex(0); setSearchUser(e.target.value); }}
          className="w-[280px]"
        />

        <Select
          value={status ?? ""}
          onValueChange={(v) => { setPageIndex(0); setStatus(v || null); }}
        >
          <SelectTrigger className="w-[180px]">
            <SelectValue placeholder="Status (any)" />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value="pending">Pending</SelectItem>
            <SelectItem value="approved">Approved</SelectItem>
            <SelectItem value="rejected">Rejected</SelectItem>
            <SelectItem value="cancelled">Cancelled</SelectItem>
            <SelectItem value="adminBlockout">Admin Blockout</SelectItem>
          </SelectContent>
        </Select>

        {/* Replace this with your date-range picker component */}
        <DatePicker
          placeholder="From date"
          value={range?.from}
          onChange={(date) => {
            setPageIndex(0);
            setRange(r => (
              { ...r, from: date }
            ));
          }}
        />
        <span>to</span>
        <DatePicker
          placeholder="To date"
          value={range?.to}
          onChange={(date) => {
            setPageIndex(0);
            setRange(r => (
              { ...r, from: range?.from, to: date }
            ));
          }}
        />

        <Button variant="ghost" onClick={resetFilters}>Reset</Button>
      </div>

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
        <DataTableServerSortedPaginated
          columns={bookingAdminColumns(true)}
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

          noResults={NoBookingsAdmin()}
        />
      )}
    </>
  )
}
