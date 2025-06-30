import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { ComboBox, type ComboBoxOption } from "@/components/ui/combo-box";
import { DatePicker } from "@/components/ui/date-picker";
import { $api } from "@/lib/api";
import type { components } from "@/types/api";
import { useEffect, useMemo, useState } from "react";
import { toast } from "sonner";

type ApiTimeSlot = components["schemas"]["TimeSlotStudent"]

// Selecte date, time, and room for a booking
export default function DateTimeRoomSelect() {
  const [date, setDate] = useState<Date | undefined>()
  const [time, setTime] = useState<ApiTimeSlot | undefined>()

  const dateStr = useMemo(() => (date ? date.toISOString().split("T")[0] : undefined), [date]);

  const { data: timeData, error: timeError, isLoading: timeIsLoading } = $api.useQuery(
    "get",
    "/availability/time-slots",
    {
      params: {
        query: { date: dateStr ?? "" }, // safe fallback to empty string
      },
    },
    {
      enabled: !!dateStr, // <== prevent calling until date is set
    }
  );

  const [timeOptions, setTimeOptions] = useState<ComboBoxOption[]>([]);

  useEffect(() => {
    if (timeError) {
      console.error("Failed to fetch time slots:", timeError);
      toast.error(timeError?.error ?? "An unexpected error occurred. Please try again later.");
      setTimeOptions([]);
      return;
    }

    if (timeData) {
      const options = timeData.map((slot) => ({
        value: slot.time_slot.id.toString(),
        label: slot.time_slot.name,
        disabled: slot.available === "Unavailable" || !slot.time_slot.student_bookable,
      }));
      setTimeOptions(options);
    } else {
      setTimeOptions([]);
    }
  }, [timeData, timeError]);

  const handleTimeChange = (option: ComboBoxOption | null) => {
    const selected = timeOptions.find(o => o.value === option?.value)
    if (selected) {
      // you could enrich this with full time_slot object if needed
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

  return (
    <>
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
                placeholder={timeIsLoading ? "Loading..." : "Select Time"}
                noOptionsPlaceholder="No available time slots"
                noOptionsMessage="No available times. Try a different date."
              />
            )}
            {/* Room */}
            {date && time && (
              <>todo</>
            )}
          </div>
        </CardContent>
      </Card>
    </>
  )
}
