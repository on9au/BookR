import { Button } from "@/components/ui/button"
import { cn } from "@/lib/utils"

export type GridOption = {
  label: string
  value: string
  disabled?: boolean
}

export type GridSelectorProps = {
  options: GridOption[]
  value?: string | null
  onChange?: (value: string) => void
}

export function GridSelector({ options, value, onChange }: GridSelectorProps) {
  return (
    <div className="grid xl:grid-cols-4 sm:grid-cols-3 grid-cols-2 gap-3">
      {options.map((opt) => {
        const isSelected = value === opt.value
        return (
          <Button
            key={opt.value}
            type="button"
            variant="ghost"
            disabled={opt.disabled}
            onClick={() => onChange?.(opt.value)}
            className={cn(
              "h-16 w-full rounded-md font-semibold transition-colors",
              "bg-muted text-black hover:bg-gray-200",
              isSelected && "border border-border underline ring-1 ring-ring",
              opt.disabled && "text-muted-foreground line-through cursor-not-allowed opacity-50"
            )}
          >
            {opt.label}
          </Button>
        )
      })}
    </div>
  )
}
