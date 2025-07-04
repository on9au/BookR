import AllTimeSlots from "@/components/tables/admin/all-time-slots"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Checkbox } from "@/components/ui/checkbox"
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from "@/components/ui/dialog"
import { Input } from "@/components/ui/input"
import { useCreateTimeSlot } from "@/hooks/use-time-slot"
import { Label } from "@radix-ui/react-label"
import { Plus } from "lucide-react"
import { useEffect, useState } from "react"
import { toast } from "sonner"

// New Time Slot Dialog
function NewTimeSlotDialog() {
  const [name, setName] = useState<string>("");
  const [startTime, setStartTime] = useState<string>("");
  const [endTime, setEndTime] = useState<string>("");
  const [studentBookingEnabled, setStudentBookingEnabled] = useState<boolean>(false);
  const [open, setOpen] = useState<boolean>(false);

  const createTimeSlot = useCreateTimeSlot();


  const onSubmit = (e: React.FormEvent) => {
    e.preventDefault();

    if (!name.trim()) {
      toast.warning("Room name cannot be empty");
      return;
    }

    if (!startTime.trim()) {
      toast.warning("Start time cannot be empty");
      return;
    }

    if (!endTime.trim()) {
      toast.warning("End time cannot be empty");
      return;
    }

    createTimeSlot.mutate({
      body: {
        name,
        start_time: startTime,
        end_time: endTime,
        student_bookable: studentBookingEnabled
      }
    });
  };

  useEffect(() => {
    if (createTimeSlot.isSuccess) {
      setOpen(false);
    }
  }, [createTimeSlot.isSuccess]);

  return (
    <Dialog open={open} onOpenChange={setOpen} defaultOpen={false}>
      <DialogTrigger asChild>
        <Button size="sm">
          <Plus /> New Time Slot
        </Button>
      </DialogTrigger>
      <DialogContent className="sm:max-w-[425px]">
        <DialogHeader>
          <DialogTitle>Create Time Slot</DialogTitle>
          <DialogDescription>
            Create a new time slot here. Click create when you&apos;re
            done.
          </DialogDescription>
        </DialogHeader>
        <div className="grid gap-4">
          <div className="grid gap-3">
            <Label htmlFor="name">Time Slot Name</Label>
            <Input
              id="name"
              name="name"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g. Recess"
            />
          </div>

          <div className="grid gap-3">
            <Label htmlFor="start-time">Start Time</Label>
            <Input
              type="time"
              id="start-time"
              step="1"
              defaultValue="10:30:00"
              value={startTime}
              onChange={(e) => setStartTime(e.target.value)}
              className="bg-background appearance-none [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none"
            />
          </div>

          <div className="grid gap-3">
            <Label htmlFor="end-time">End Time</Label>
            <Input
              type="time"
              id="end-time"
              step="1"
              defaultValue="11:30:00"
              value={endTime}
              onChange={(e) => setEndTime(e.target.value)}
              className="bg-background appearance-none [&::-webkit-calendar-picker-indicator]:hidden [&::-webkit-calendar-picker-indicator]:appearance-none"
            />
          </div>

          <div className="grid gap-3">
            <div className="flex items-center space-x-2">
              <Checkbox
                id="student-bookable"
                checked={studentBookingEnabled}
                onCheckedChange={(checked) => setStudentBookingEnabled(!!checked)}
              />
              <Label htmlFor="student-bookable">Allow students to book this time slot</Label>
            </div>
          </div>
        </div>
        <DialogFooter>
          <DialogClose asChild>
            <Button variant="outline">Cancel</Button>
          </DialogClose>
          <Button type="submit" disabled={createTimeSlot.isPending} onClick={onSubmit}>
            {createTimeSlot.isPending ? "Creating..." : "Create Time Slot"}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog >
  )
}

// Admin Time Slots Management Page
export default function AdminTimeSlotsPage() {
  return (
    <Card>
      <CardHeader>
        <CardTitle>All Time Slots</CardTitle>
        <CardAction>
          <NewTimeSlotDialog />
        </CardAction>
      </CardHeader>
      <CardContent>
        <AllTimeSlots />
      </CardContent>
    </Card>
  )
}
