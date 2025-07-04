import { Button } from "@/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { ComboBox, type ComboBoxOption } from "@/components/ui/combo-box";
import { DatePicker } from "@/components/ui/date-picker";
import { GridSelector, type GridOption } from "@/components/ui/grid-selector";
import { useCreateTempLock } from "@/hooks/use-temp-lock";
import { $api } from "@/lib/api";
import type { components } from "@/types/api";
import { ArrowRight, LoaderCircle } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

type ApiTimeSlot = components["schemas"]["TimeSlotStudent"]
type ApiRoom = components["schemas"]["RoomStudent"]

// Select date, time, and room for a booking
export default function DateTimeRoomSelect() {
  const [date, setDate] = useState<Date | undefined>()
  const [time, setTime] = useState<ApiTimeSlot | undefined>()
  const [room, setRoom] = useState<ApiRoom | undefined>(undefined);

  const [timeOptions, setTimeOptions] = useState<ComboBoxOption[]>([]);
  const [roomOptions, setRoomOptions] = useState<GridOption[]>([]);

  const dateStr = useMemo(() => (date ? date.toLocaleDateString("en-CA") : undefined), [date]);

  const createTempLock = useCreateTempLock();

  const [visibleMonth, setVisibleMonth] = useState(() => new Date());

  const from = new Date(visibleMonth.getFullYear(), visibleMonth.getMonth(), 1);
  const to = new Date(visibleMonth.getFullYear(), visibleMonth.getMonth() + 1, 0);


  // Get unavailable dates
  const unavailableQuery = $api.useQuery(
    "get",
    "/availability/unavailable-dates",
    {
      params: {
        query: {
          from: from.toLocaleDateString("en-CA"),
          to: to.toLocaleDateString("en-CA"),
        },
      },
    },
  )

  // Usememo to transform unavailable dates into Date objects
  const unavailableDates = useMemo(
    () => unavailableQuery.data?.map((d) => new Date(d)) ?? [],
    [unavailableQuery.data]
  );

  // Get available time slots
  const timeQuery = $api.useQuery(
    "get",
    "/availability/time-slots",
    {
      params: {
        query: { date: dateStr ?? "" }, // safe fallback to empty string
      },
    },
    {
      enabled: !!dateStr, // prevent calling until date is set
      cacheTime: 0, // disable caching to always get fresh data
      refetchOnWindowFocus: true, // prevent stale data
      refetchInterval: 60000, // refetch every minute to keep time slots fresh
    }
  );

  // Get available rooms
  const roomQuery = $api.useQuery(
    "get",
    "/availability/rooms",
    {
      params: {
        query: {
          date: dateStr ?? "",
          "time-id": time?.id ?? 0,
        }
      }
    },
    {
      enabled: !!dateStr && !!time, // prevent calling until date and time are set
      cacheTime: 0, // disable caching to always get fresh data
      refetchOnWindowFocus: true, // prevent stale data
      refetchInterval: 60000, // refetch every minute to keep time slots fresh
    }
  );

  useEffect(() => {
    if (dateStr) timeQuery.refetch();
  }, [dateStr, timeQuery]);

  useEffect(() => {
    if (dateStr && time?.id) roomQuery.refetch();
  }, [dateStr, roomQuery, time?.id]);

  // Handle time options
  useEffect(() => {
    if (timeQuery.error) {
      console.error("Failed to fetch time slots:", timeQuery.error);
      toast.error(timeQuery.error?.error ?? "An unexpected error occurred. Please try again later.");
      setTimeOptions([]);
      return;
    }

    if (timeQuery.data) {
      const options = timeQuery.data.map((slot) => ({
        value: slot.time_slot.id.toString(),
        label: slot.time_slot.name,
        disabled: slot.available === "Unavailable" || !slot.time_slot.student_bookable,
      }));
      setTimeOptions(options);
    } else {
      setTimeOptions([]);
    }
  }, [timeQuery.data, timeQuery.error]);

  // Handle room options
  useEffect(() => {
    if (roomQuery.error) {
      console.error("Failed to fetch rooms:", roomQuery.error);
      toast.error(roomQuery.error?.error ?? "An unexpected error occurred. Please try again later.");
      setRoomOptions([]);
      return;
    }

    if (roomQuery.data) {
      const options = roomQuery.data.map((room) => ({
        label: room.room.name,
        value: room.room.id.toString(),
        disabled: room.available === "Unavailable",
      }));
      setRoomOptions(options);
    } else {
      setRoomOptions([]);
    }
  }, [roomQuery.data, roomQuery.error])

  const handleTimeChange = (option: ComboBoxOption | null) => {
    const selected = timeOptions.find(o => o.value === option?.value)
    if (selected) {
      // could enrich this with full time_slot object if needed
      setTime({
        id: parseInt(selected.value),
        name: selected.label,
        start_time: "",
        end_time: "",
        student_bookable: true,
      })
    } else {
      setTime(undefined)
    }
  }

  const handleRoomChange = (value: string) => {
    const selected = roomOptions.find(o => o.value === value);
    if (selected) {
      setRoom({
        id: parseInt(selected.value),
        name: selected.label,
      });
    } else {
      setRoom(undefined);
    }
  }

  // Handle form submission
  const onSubmit = (e: React.FormEvent<HTMLFormElement>) => {
    e.preventDefault();
    createTempLock.mutate({ body: { date: dateStr ?? "", room_id: room?.id ?? 0, time_id: time?.id ?? 0 } });
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-6">
      <Card>
        <CardHeader>
          <CardTitle>
            Select a Date and Time
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="flex flex-col gap-4 max-w-lg">
            {/* Date */}
            <DatePicker
              label="Date"
              value={date}
              onChange={setDate}
              onMonthChange={(m) => setVisibleMonth(m)}
              showOutsideDays={false} // otherwise it shows the previous/next month days
              disabled={(date) =>
                date < new Date() ||
                unavailableDates.some(
                  (d) =>
                    d.getFullYear() === date.getFullYear() &&
                    d.getMonth() === date.getMonth() &&
                    d.getDate() === date.getDate()
                )
              }
            />
            {/* Time */}
            {date && (
              <ComboBox
                label="Time"
                options={timeOptions}
                value={
                  time ? { value: time.id.toString(), label: time.name } : null
                }
                onChange={handleTimeChange}
                placeholder={timeQuery.isLoading ? "Loading..." : "Select Time"}
                noOptionsPlaceholder="No available time slots"
                noOptionsMessage="No available times."
              />
            )}
          </div>
        </CardContent>
      </Card>
      {time && date && (
        <Card>
          <CardHeader>
            <CardTitle>
              Select a Room
            </CardTitle>
          </CardHeader>
          <CardContent>
            {timeQuery.isLoading ? (
              <>Loading...</>
            ) : (
              <GridSelector
                options={roomOptions}
                value={room?.id.toString() ?? null}
                onChange={handleRoomChange}
              />
            )}
          </CardContent>
        </Card>
      )}
      <Button disabled={!date || !time || !room} type="submit" className="cursor-pointer">
        {createTempLock.isPending && (
          <LoaderCircle className="h-4 w-4 animate-spin" />
        )}
        {createTempLock.isPending ? "Creating Temporary Lock..." : "Next"}
        {!createTempLock.isPending && (
          <ArrowRight />
        )}
      </Button>
    </form>
  )
}
