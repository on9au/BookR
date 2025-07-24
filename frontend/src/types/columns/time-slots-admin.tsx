import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { DataTableColumnHeader } from "@/components/ui/data-table-column-header";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import type { components } from "@/types/api";
import type { ColumnDef } from "@tanstack/react-table";
import { MoreHorizontal } from "lucide-react";



export function timeSlotAdminColumns(
  onDeleteTimeSlot: (timeId: number) => void,
  onChangeStudentBookable: (timeId: number, changeToBookable: boolean) => void
): ColumnDef<components["schemas"]["TimeSlotAdmin"]>[] {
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
      accessorKey: "name",
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Name" />
        )
      },
    },
    {
      accessorKey: "start_time",
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Start Time" />
        )
      },
    },
    {
      accessorKey: "end_time",
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="End Time" />
        )
      },
    },
    {
      accessorKey: "student_bookable",
      cell: ({ row }) => {
        const isBookable = row.getValue("student_bookable") as boolean;
        return (
          <div className="flex items-center">
            <Checkbox
              checked={isBookable}
              disabled
            />
          </div>
        )
      },
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Student Bookable" />
        )
      },
    },
    {
      accessorKey: "created_at",
      cell: ({ row }) => new Date(row.getValue("created_at")).toLocaleDateString(),
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Created At" />
        )
      },
    },
    {
      accessorKey: "updated_at",
      cell: ({ row }) => new Date(row.getValue("updated_at")).toLocaleDateString(),
      header: ({ column }) => {
        return (
          <DataTableColumnHeader column={column} title="Updated At" />
        )
      },
    },
    {
      id: "actions",
      cell: ({ row }) => {
        const room = row.original;
        return (
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button variant="ghost" className="h-8 w-8 p-0">
                <span className="sr-only">Open menu</span>
                <MoreHorizontal className="h-4 w-4" />
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem onClick={(e) => {
                e.preventDefault();
                const newBookableStatus = !room.student_bookable;
                onChangeStudentBookable(room.id, newBookableStatus);
              }}>
                Toggle Student Bookable
              </DropdownMenuItem>
              <DropdownMenuItem variant="destructive" onClick={(e) => {
                e.preventDefault();
                onDeleteTimeSlot(room.id);
              }}>
                Delete Time Slot
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        );
      }
    }
  ]
}
