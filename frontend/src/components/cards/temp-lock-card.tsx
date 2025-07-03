import type { components } from "@/types/api";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";

type ApiTemporaryLock = components["schemas"]["TemporaryLock"]

// Temporary Lock Details Card for 2nd page of booking creation
// Mainly for mobile view
export default function TempLockDetailsCard({ lock }: { lock: ApiTemporaryLock }) {
  return (
    <Card className="lg:hidden">
      <CardHeader>
        <CardTitle>
          Booking Details
        </CardTitle>
      </CardHeader>
      <CardContent className="flex flex-col gap-6">
        <div>
          <div className="text-muted-foreground">Date:</div>
          <div className="font-medium">
            {new Date(lock.date).toLocaleDateString("en-AU")}
          </div>
        </div>

        <div>
          <div className="text-muted-foreground">Time:</div>
          <div className="font-medium">{lock.time_slot.name}</div>
        </div>

        <div>
          <div className="text-muted-foreground">Room:</div>
          <div className="font-medium">{lock.room.name}</div>
        </div>
      </CardContent>
    </Card>
  )
}
