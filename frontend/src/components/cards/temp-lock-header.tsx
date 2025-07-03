import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { CalendarDays, ChevronLeft, Clock, Dot, MapPin, Timer } from "lucide-react"
import { CountdownTimer } from "@/components/countdown"
import { Link, useNavigate } from "react-router"
import type { components } from "@/types/api"
import { Tooltip, TooltipContent, TooltipTrigger } from "../ui/tooltip"
import { AlertDialog, AlertDialogAction, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogTitle } from "../ui/alert-dialog"
import { toast } from "sonner"
import { useState } from "react"

type ApiTemporaryLock = components["schemas"]["TemporaryLock"]

// Temporary Lock Sticky Header for the booking details page
// This card displays the booking date, time, room, and countdown timer
// Hides the booking information on mobile view.
// Please use BookingDetailsCard to display booking details for mobile view.
export function TempLockDetailsHeader({ lock }: { lock: ApiTemporaryLock }) {
  const navigate = useNavigate()

  const [showExpiredAlert, setShowExpiredAlert] = useState(false)

  return (
    <>
      <Card className="flex items-center justify-between px-3.5 py-1 shadow-sm sticky top-20 z-20">
        <div className="flex items-center gap-12 max-lg:justify-between w-full lg:justify-center">
          {/* Back Button */}
          <Button variant="ghost" size="sm" className="flex items-center gap-2" onClick={() => navigate(-1)}>
            <ChevronLeft className="size-4 mr-1" />
            Back
          </Button>

          {/* Booking Information (hidden on mobile) */}
          <span className="max-lg:hidden flex gap-2 text-sm items-center font-medium cursor-default">
            <Tooltip>
              <TooltipTrigger className="flex items-center gap-2">
                <CalendarDays className="size-4 mr-1" />
                {new Date(lock.date).toLocaleDateString("en-AU")}
              </TooltipTrigger>
              <TooltipContent>
                <p>
                  {new Date(lock.date).toLocaleDateString("en-AU", {
                    weekday: "long",
                    day: "numeric",
                    month: "long",
                    year: "numeric",
                  })}
                </p>
              </TooltipContent>
            </Tooltip>
            <Dot />
            <Tooltip>
              <TooltipTrigger className="flex items-center gap-2">
                <Clock className="size-4 mr-1" />
                {lock.time_slot.name}
              </TooltipTrigger>
              <TooltipContent>
                <p>
                  {lock.time_slot.start_time} to {lock.time_slot.end_time}
                </p>
              </TooltipContent>
            </Tooltip>
            <Dot />
            <div className="flex items-center gap-2">
              <MapPin className="size-4 mr-1" />
              {lock.room.name}
            </div>
          </span>

          {/* Time Limit */}
          <span className="flex gap-2 text-sm items-center font-medium px-2.5 cursor-default">
            <Timer className="size-4 mr-1" />
            <CountdownTimer
              endTimeUtc={lock.expires_at}
              className="font-mono"
              zeroClassName="font-mono text-destructive font-bold animate-pulse"
              threshold={60000} // 1 min
              thresholdClassName="font-mono text-yellow-600 font-medium"
              onZero={() => setShowExpiredAlert(true)}
              onThreshold={() => { toast.warning("Your booking lock is about to expire in 1 minute. Please complete your booking.") }}
            />
          </span>
        </div>
      </Card>
      <AlertDialog open={showExpiredAlert} onOpenChange={setShowExpiredAlert}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>Booking Lock Expired</AlertDialogTitle>
            <AlertDialogDescription>
              Your temporary booking lock has expired. Please go back and choose a new time.
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogAction asChild>
              <Link to="/student/bookings/new">
                Go Back
              </Link>
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}

