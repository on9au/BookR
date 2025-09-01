import BookingStatusBadge from "@/components/booking-status-badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";
import { Link } from "react-router";

export function bookingAdminColumns(selector: boolean): ColumnDef<components["schemas"]["BookingAdmin"]>[] {
  if (selector) {
    return [
      {
        id: "select",
        header: ({ table }) => (
          <Checkbox
            aria-label="Select all"
            checked={
              table.getIsAllPageRowsSelected()
                ? true
                : table.getIsSomePageRowsSelected()
                  ? "indeterminate"
                  : false
            }
            onCheckedChange={(v) => table.toggleAllPageRowsSelected(!!v)}
          />
        ),
        cell: ({ row }) => (
          <Checkbox
            aria-label="Select row"
            checked={row.getIsSelected()}
            onCheckedChange={(v) => row.toggleSelected(!!v)}
          />
        ),
        enableSorting: false,
        enableHiding: false,
        size: 32,

      },
      {
        accessorKey: "id",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="ID" />
          )
        },
      },
      {
        accessorKey: "date",
        cell: ({ row }) => new Date(row.getValue("date")).toLocaleDateString(),
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Date" />
          )
        },
      },
      {
        accessorKey: "userId",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="User ID" />
          )
        },
      },
      {
        accessorKey: "timeSlotName",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Time Slot" unsortable />
          )
        },
      },
      {
        accessorKey: "roomName",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Room" unsortable />
          )
        },
      },
      {
        accessorKey: "status",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Status" />
          )
        },
        cell: ({ row }) => {
          const status = row.original.status

          return <BookingStatusBadge status={status} />

        }
      },
      {
        accessorKey: "createdAt",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Created At" />
          )
        },
        cell: ({ row }) => new Date(row.getValue("createdAt")).toLocaleString(),
      },
      {
        accessorKey: "updatedAt",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Updated At" />
          )
        },
        cell: ({ row }) => new Date(row.getValue("updatedAt")).toLocaleString(),
      },
      {
        id: "actions",
        cell: ({ row }) => {
          const booking = row.original

          return (
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" className="h-8 w-8 p-0">
                  <span className="sr-only">Open menu</span>
                  <MoreHorizontal className="h-4 w-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem asChild>
                  <Link to={`/admin/bookings/${booking.id.toString()}`}>
                    Manage booking details
                  </Link>
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          )
        },
      },
    ]
  } else {
    return [
      {
        accessorKey: "id",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="ID" />
          )
        },
      },
      {
        accessorKey: "date",
        cell: ({ row }) => new Date(row.getValue("date")).toLocaleDateString(),
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Date" />
          )
        },
      },
      {
        accessorKey: "userId",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="User ID" />
          )
        },
      },
      {
        accessorKey: "timeSlotName",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Time Slot" unsortable />
          )
        },
      },
      {
        accessorKey: "roomName",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Room" unsortable />
          )
        },
      },
      {
        accessorKey: "status",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Status" />
          )
        },
        cell: ({ row }) => {
          const status = row.original.status

          return <BookingStatusBadge status={status} />

        }
      },
      {
        accessorKey: "createdAt",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Created At" />
          )
        },
        cell: ({ row }) => new Date(row.getValue("createdAt")).toLocaleString(),
      },
      {
        accessorKey: "updatedAt",
        header: ({ column }) => {
          return (
            <DataTableColumnHeader column={column} title="Updated At" />
          )
        },
        cell: ({ row }) => new Date(row.getValue("updatedAt")).toLocaleString(),
      },
      {
        id: "actions",
        cell: ({ row }) => {
          const booking = row.original

          return (
            <DropdownMenu>
              <DropdownMenuTrigger asChild>
                <Button variant="ghost" className="h-8 w-8 p-0">
                  <span className="sr-only">Open menu</span>
                  <MoreHorizontal className="h-4 w-4" />
                </Button>
              </DropdownMenuTrigger>
              <DropdownMenuContent align="end">
                <DropdownMenuItem asChild>
                  <Link to={`/admin/bookings/${booking.id.toString()}`}>
                    Manage booking details
                  </Link>
                </DropdownMenuItem>
              </DropdownMenuContent>
            </DropdownMenu>
          )
        },
      },
    ]
  }
}
