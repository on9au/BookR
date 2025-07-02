import { useEffect, useRef, useState } from "react"

function formatMMSS(ms: number) {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000))
  const minutes = Math.floor(totalSeconds / 60)
  const seconds = totalSeconds % 60

  return `${minutes.toString().padStart(2, "0")}:${seconds
    .toString()
    .padStart(2, "0")}`
}


type CountdownTimerProps = {
  endTimeUtc: string
  className?: string
  zeroClassName?: string
  thresholdClassName?: string
  threshold?: number // in milliseconds
  onZero?: () => void
  onThreshold?: () => void
}

// A countdown timer component
export function CountdownTimer({
  endTimeUtc,
  className,
  zeroClassName,
  thresholdClassName,
  threshold,
  onZero,
  onThreshold,
}: CountdownTimerProps) {
  const [remaining, setRemaining] = useState(() => {
    const now = new Date()
    const end = new Date(endTimeUtc)
    return end.getTime() - now.getTime()
  })

  const hasTriggeredZero = useRef(false)
  const hasTriggeredThreshold = useRef(false)

  useEffect(() => {
    const interval = setInterval(() => {
      const now = new Date()
      const end = new Date(endTimeUtc)
      const diff = end.getTime() - now.getTime()
      setRemaining(diff)

      // Trigger onZero once
      if (diff <= 0 && !hasTriggeredZero.current) {
        hasTriggeredZero.current = true
        onZero?.()
      }

      // Trigger onThreshold once
      if (
        threshold !== undefined &&
        diff <= threshold &&
        !hasTriggeredThreshold.current
      ) {
        hasTriggeredThreshold.current = true
        onThreshold?.()
      }
    }, 1000)

    return () => clearInterval(interval)
  }, [endTimeUtc, onZero, threshold, onThreshold])

  // Determine which class to use
  let appliedClass = className
  if (remaining <= 0 && zeroClassName) {
    appliedClass = zeroClassName
  } else if (threshold !== undefined && remaining <= threshold && thresholdClassName) {
    appliedClass = thresholdClassName
  }

  return <span className={appliedClass}>{formatMMSS(remaining)}</span>
}

