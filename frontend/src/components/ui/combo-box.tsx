import * as React from "react"
import { Button } from "@/components/ui/button"
import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/components/ui/command"
import {
  Drawer,
  DrawerContent,
  DrawerTrigger,
} from "@/components/ui/drawer"
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover"
import { useIsMobile } from "@/hooks/use-mobile"
import { Label } from "./label"
import { ChevronsUpDown } from "lucide-react"

export type ComboBoxOption = {
  value: string
  label: string
  disabled?: boolean
}

type ComboBoxProps = {
  label?: string
  options: ComboBoxOption[]
  value?: ComboBoxOption | null
  onChange?: (value: ComboBoxOption | null) => void
  placeholder?: string
  noOptionsPlaceholder?: string
  noOptionsMessage?: string
  disabled?: boolean
}

export function ComboBox({
  label,
  options,
  value,
  onChange,
  placeholder = "+ Select",
  noOptionsPlaceholder = "No options available",
  noOptionsMessage = "No results found.",
  disabled = false,
}: ComboBoxProps) {
  const [open, setOpen] = React.useState(false)
  const isMobile = useIsMobile()
  const [internalValue, setInternalValue] = React.useState<ComboBoxOption | null>(value ?? null)

  React.useEffect(() => {
    if (value !== undefined) setInternalValue(value)
  }, [value])

  const handleSelect = (val: string) => {
    const selected = options.find((opt) => opt.value === val && !opt.disabled) ?? null
    setInternalValue(selected)
    onChange?.(selected)
    setOpen(false)
  }

  const selected = value ?? internalValue

  const ComboUI = (
    <div className="flex flex-col gap-3">
      {label && <Label className="px-1">{label}</Label>}
      <div className="relative">
        <Button
          type="button"
          variant="outline"
          className="w-full justify-start pr-10"
          onClick={() => setOpen(true)}
          disabled={options.length === 0 || disabled}
        >
          {options.length === 0 ? noOptionsPlaceholder : selected ? selected.label : placeholder}
        </Button>
        <div className="absolute top-1/2 right-2 size-6 -translate-y-1/2 flex items-center justify-center pointer-events-none">
          <ChevronsUpDown className="size-3.5" />
        </div>
      </div>
    </div>
  )

  const ListUI = (
    <Command>
      <CommandInput placeholder="Search..." />
      <CommandList>
        <CommandEmpty>{noOptionsMessage}</CommandEmpty>
        <CommandGroup>
          {options.map((opt) => (
            <CommandItem
              key={opt.value}
              value={`${opt.value} ${opt.label}`}
              disabled={opt.disabled}
              onSelect={() => handleSelect(opt.value)}
            >
              {opt.label}
            </CommandItem>
          ))}
        </CommandGroup>
      </CommandList>
    </Command>
  )

  if (isMobile) {
    return (
      <Drawer open={open} onOpenChange={setOpen}>
        <DrawerTrigger asChild>{ComboUI}</DrawerTrigger>
        <DrawerContent>
          <div className="mt-4 border-t">{ListUI}</div>
        </DrawerContent>
      </Drawer>
    )
  }


  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>{ComboUI}</PopoverTrigger>
      <PopoverContent className="w-[200px] p-0" align="start">
        {ListUI}
      </PopoverContent>
    </Popover>
  )
}
