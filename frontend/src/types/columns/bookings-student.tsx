import BookingStatusBadge from "@/components/booking-status-badge";
import { Button } from "@/components/ui/button";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";
import { Link } from "react-router";

export const bookingStudentColumns: ColumnDef<components["schemas"]["BookingStudent"]>[] = [
  {
    accessorKey: "date",
    cell: ({ row }) => new Date(row.getValue("date")).toLocaleDateString(),
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Date" />
      )
    }
  },
  {
    accessorKey: "timeSlotName",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Time" unsortable />
      )
    }
  },
  {
    accessorKey: "roomName",
    header: ({ column }) => {
      return (
        <DataTableColumnHeader column={column} title="Room" unsortable />
      )
    }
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
              <Link to={`/student/bookings/${booking.id.toString()}`}>
                View booking details
              </Link>
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      )
    },
  },
]
