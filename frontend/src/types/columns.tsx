import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { ArrowUpDown, Check, CircleQuestionMark, Loader, Minus, MoreHorizontal, X } from "lucide-react";
import { Link } from "react-router";

export const booking_student_columns: ColumnDef<components["schemas"]["BookingStudent"]>[] = [
  {
    accessorKey: "date",
    cell: ({ row }) => new Date(row.getValue("date")).toLocaleDateString(),
    header: ({ column }) => {
      return (
        <Button
          variant="ghost"
          onClick={() => column.toggleSorting(column.getIsSorted() === "asc")}
        >
          Date
          <ArrowUpDown className="ml-2 h-4 w-4" />
        </Button >
      )
    }
  },
  {
    accessorKey: "time_slot_name",
    header: "Time",
  },
  {
    accessorKey: "room_name",
    header: "Room",
  },
  {
    accessorKey: "status",
    header: "Status",
    cell: ({ row }) => {
      const status = row.original.status

      switch (status) {
        case "Pending":
          return (
            <Badge
              variant="secondary"
              className="bg-yellow-300 text-black"
            >
              <Loader />
              Pending
            </Badge>
          )
        case "Approved":
          return (
            <Badge
              variant="secondary"
              className="bg-green-300 text-black"
            >
              <Check />
              Approved
            </Badge>
          )
        case "Rejected":
          return (
            <Badge
              variant="secondary"
              className="bg-red-300 text-black"
            >
              <X />
              Rejected
            </Badge>
          )
        case "Cancelled":
          return (
            <Badge
              variant="secondary"
              className="bg-gray-300 text-black"
            >
              <Minus />
              Cancelled
            </Badge>
          )
        default:
          return (
            <Badge
              variant="secondary"
              className="bg-gray-300 text-black"
            >
              <CircleQuestionMark />
              Unknown
            </Badge>
          )
      }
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
            <DropdownMenuItem>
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
