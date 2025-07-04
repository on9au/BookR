import * as React from "react"
import { CalendarIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Calendar } from "@/components/ui/calendar"
import { Input } from "@/components/ui/input"
import { Label } from "@/components/ui/label"
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover"
import type { Matcher } from "react-day-picker"

function formatDate(date: Date | undefined, locale = "en-US") {
  if (!date) return ""
  return date.toLocaleDateString(locale, {
    day: "2-digit",
    month: "long",
    year: "numeric",
  })
}

function isValidDate(date: Date | undefined) {
  return !!date && !isNaN(date.getTime())
}

type DatePickerProps = {
  label?: string
  id?: string
  value?: Date
  onChange?: (date: Date | undefined) => void
  onMonthChange?: (month: Date) => void
  placeholder?: string
  locale?: string
  disabled?: Matcher | Matcher[] | undefined
  showOutsideDays?: boolean
}

export function DatePicker({
  label = "Select Date",
  id = "date",
  value,
  onChange,
  onMonthChange,
  placeholder,
  locale = "en-AU",
  disabled,
  showOutsideDays = true,
}: DatePickerProps) {
  const [open, setOpen] = React.useState(false)
  const [internalDate, setInternalDate] = React.useState<Date | undefined>(value)
  const [month, setMonth] = React.useState<Date | undefined>(value)
  const [inputValue, setInputValue] = React.useState(formatDate(value, locale))

  const handleSelect = (date: Date | undefined) => {
    setInternalDate(date)
    setInputValue(formatDate(date, locale))
    setOpen(false)
    onChange?.(date)
  }

  const handleInputChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const raw = e.target.value
    const parsed = new Date(raw)
    setInputValue(raw)
    if (isValidDate(parsed)) {
      setInternalDate(parsed)
      setMonth(parsed)
      onChange?.(parsed)
    }
  }

  return (
    <div className="flex flex-col gap-3">
      {label && (
        <Label htmlFor={id} className="px-1">
          {label}
        </Label>
      )}
      <div className="relative flex gap-2">
        <Input
          id={id}
          value={inputValue}
          placeholder={placeholder ?? formatDate(value, locale)}
          className="bg-background pr-10"
          onChange={handleInputChange}
          onKeyDown={(e) => {
            if (e.key === "ArrowDown") {
              e.preventDefault()
              setOpen(true)
            }
          }}
        />
        <Popover open={open} onOpenChange={setOpen}>
          <PopoverTrigger asChild>
            <Button
              variant="ghost"
              className="absolute top-1/2 right-2 size-6 -translate-y-1/2"
            >
              <CalendarIcon className="size-3.5" />
              <span className="sr-only">Select date</span>
            </Button>
          </PopoverTrigger>
          <PopoverContent
            className="w-auto overflow-hidden p-0"
            align="end"
            alignOffset={-8}
            sideOffset={10}
          >
            <Calendar
              mode="single"
              selected={internalDate}
              captionLayout="dropdown"
              month={month}
              onMonthChange={(m) => {
                setMonth(m)
                onMonthChange?.(m) // forward prop
              }}
              disabled={disabled}
              onSelect={handleSelect}
              showOutsideDays={showOutsideDays}
            />
          </PopoverContent>
        </Popover>
      </div>
    </div>
  )
}
