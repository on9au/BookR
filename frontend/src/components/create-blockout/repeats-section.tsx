import { Card, CardHeader, CardTitle, CardContent } from "@/components/ui/card";
import { ComboBox, type ComboBoxOption } from "@/components/ui/combo-box";
import { DatePicker } from "@/components/ui/date-picker";
import { Label } from "@/components/ui/label";
import { Input } from "@/components/ui/input";
import { Checkbox } from "@/components/ui/checkbox";
import type { components } from "@/types/api";

type ApiBlockoutRepeatType = components["schemas"]["BlockoutRecurrence"]["type"];
type ApiWeekday = components["schemas"]["WeekdayDto"];

// BlockoutRepeatSection component props
interface Props {
  repeatType: ApiBlockoutRepeatType | undefined;
  setRepeatType: (t: ApiBlockoutRepeatType | undefined) => void;
  repeatUntil: Date | undefined;
  setRepeatUntil: (d: Date | undefined) => void;
  repeatInterval: number;
  setRepeatInterval: (n: number) => void;
  repeatDays: ApiWeekday[];
  toggleRepeatDay: (d: ApiWeekday) => void;
  repeatTypeOptions: ComboBoxOption[];
  weekdays: ApiWeekday[];
}

// Section for blockout repeat settings
export function BlockoutRepeatSection({
  repeatType,
  setRepeatType,
  repeatUntil,
  setRepeatUntil,
  repeatInterval,
  setRepeatInterval,
  repeatDays,
  toggleRepeatDay,
  repeatTypeOptions,
  weekdays,
}: Props) {
  const handleRepeatTypeChange = (option: ComboBoxOption | null) => {
    if (option) setRepeatType(option.value as ApiBlockoutRepeatType);
    else setRepeatType(undefined);
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>Repeats</CardTitle>
      </CardHeader>
      <CardContent>
        <div className="flex flex-col gap-4 max-w-lg">
          <ComboBox
            label="Repeat Type"
            options={repeatTypeOptions}
            value={repeatType ? { value: repeatType, label: repeatType.charAt(0).toUpperCase() + repeatType.slice(1) } : null}
            onChange={handleRepeatTypeChange}
            placeholder="Select Type"
            noOptionsPlaceholder="No repeat types"
            noOptionsMessage="No repeat types."
          />
          {repeatType && repeatType !== "none" && (
            <>
              <DatePicker
                label="Repeat Until"
                value={repeatUntil}
                onChange={setRepeatUntil}
                disabled={(d) => d < new Date()}
              />
              <div className="flex flex-col gap-3">
                <Label className="px-1">Repeat Interval (days)</Label>
                <Input
                  type="number"
                  min={1}
                  value={repeatInterval}
                  onChange={(e) => setRepeatInterval(parseInt(e.target.value))}
                  placeholder="Repeat every x week(s)"
                />
              </div>
              {repeatType === "weekly" && (
                <div className="flex flex-col gap-3">
                  <Label className="px-1">Repeat Days</Label>
                  {weekdays.map((day) => (
                    <div key={day} className="flex items-center gap-2">
                      <Checkbox
                        id={`repeat-day-${day}`}
                        checked={repeatDays.includes(day)}
                        onCheckedChange={() => toggleRepeatDay(day)}
                      />
                      <Label htmlFor={`repeat-day-${day}`}>{day}</Label>
                    </div>
                  ))}
                </div>
              )}
            </>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
