import BookingStatusBadge from "@/components/booking-status-badge";
import { Button } from "@/components/ui/button";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";
import { Link } from "react-router";

export const bookingAdminColumns: ColumnDef<components["schemas"]["BookingAdmin"]>[] = [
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
    accessorKey: "user_id",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="User ID" />
      )
    },
  },
  {
    accessorKey: "time_slot_name",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Time Slot" />
      )
    },
  },
  {
    accessorKey: "room_name",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Room" />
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
    accessorKey: "created_at",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Created At" />
      )
    },
    cell: ({ row }) => new Date(row.getValue("created_at")).toLocaleString(),
  },
  {
    accessorKey: "updated_at",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Updated At" />
      )
    },
    cell: ({ row }) => new Date(row.getValue("updated_at")).toLocaleString(),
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
