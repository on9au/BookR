import type { ComboBoxOption } from "@/components/ui/combo-box";
import { ComboBox } from "@/components/ui/combo-box";
import { DatePicker } from "@/components/ui/date-picker";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import type { components } from "@/types/api";

type ApiTimeSlot = components["schemas"]["TimeSlotAdmin"];
type ApiRoom = components["schemas"]["RoomAdmin"];

// Props for the BlockoutDateTimeRoomSection component
interface Props {
  date: Date | undefined;
  setDate: (d: Date | undefined) => void;
  time: ApiTimeSlot | undefined;
  setTime: (t: ApiTimeSlot | undefined) => void;
  room: ApiRoom | undefined;
  setRoom: (r: ApiRoom | undefined) => void;
  timeOptions: ComboBoxOption[];
  roomOptions: ComboBoxOption[];
  timeQueryLoading: boolean;
}

// Date, time, and room selection section for blockout creation
export function BlockoutDateTimeRoomSection({
  date,
  setDate,
  time,
  setTime,
  room,
  setRoom,
  timeOptions,
  roomOptions,
  timeQueryLoading,
}: Props) {
  const handleTimeChange = (option: ComboBoxOption | null) => {
    const selected = timeOptions.find((o) => o.value === option?.value);
    if (selected) {
      setTime({
        id: parseInt(selected.value),
        name: selected.label,
        start_time: "",
        end_time: "",
        student_bookable: true,
        created_at: "",
        updated_at: "",
      });
    } else setTime(undefined);
  };

  const handleRoomChange = (option: ComboBoxOption | null) => {
    const selected = roomOptions.find((o) => o.value === option?.value);
    if (selected) {
      setRoom({
        id: parseInt(selected.value),
        name: selected.label,
        created_at: "",
      });
    } else setRoom(undefined);
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>Select a Date, Time, and Room</CardTitle>
      </CardHeader>
      <CardContent>
        <div className="flex flex-col gap-4 max-w-lg">
          <DatePicker
            label="Date"
            value={date}
            onChange={setDate}
            disabled={(date) => date < new Date()}
          />
          <ComboBox
            label="Time"
            options={timeOptions}
            value={time ? { value: time.id.toString(), label: time.name } : null}
            onChange={handleTimeChange}
            placeholder={timeQueryLoading ? "Loading..." : "Select Time"}
            noOptionsPlaceholder="No time slots"
            noOptionsMessage="No times."
          />
          <ComboBox
            label="Room"
            options={roomOptions}
            value={room ? { value: room.id.toString(), label: room.name } : null}
            onChange={handleRoomChange}
            placeholder={timeQueryLoading ? "Loading..." : "Select Room"}
            noOptionsPlaceholder="No rooms"
            noOptionsMessage="No rooms."
          />
        </div>
      </CardContent>
    </Card>
  );
}
