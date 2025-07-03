import { Link } from "react-router";
import { Button } from "../../ui/button";
import { Plus } from "lucide-react";

// No bookings call to action component
export default function NoBookingsStudent() {
  return (
    <div className="text-center py-10">
      <h3 className="text-lg font-medium">No bookings yet</h3>
      <p className="text-muted-foreground mb-4">Start by creating a new booking.</p>
      <Button asChild>
        <Link to="/student/bookings/new">
          <Plus />
          New Booking
        </Link>
      </Button>
    </div>

  )
}
