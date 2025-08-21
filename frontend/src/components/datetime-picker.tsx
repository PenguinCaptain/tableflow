"use client";
import * as React from "react";
import { useEffect, useMemo, useState } from "react";
import { DateTime } from "luxon";
import { CalendarIcon, ChevronDownIcon, ClockIcon } from "lucide-react";

import { Button } from "@/components/ui/button";
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select";
import { Popover, PopoverContent, PopoverTrigger } from "@/components/ui/popover";
import { Calendar } from "@/components/ui/calendar";
import { cn } from "@/lib/utils";

export type DateTimeValue = string | undefined; // RFC3339 with offset

export function parseDateTime(datetime: DateTimeValue): DateTime | undefined {
    if (!datetime) return undefined;
    // Parse the instant and convert to LOCAL zone for display & editing
    const dt = DateTime.fromISO(datetime, { setZone: true });

    if (!dt.isValid) return undefined;

    return dt.toLocal();
}

function DatePicker({
    dateTime,
    onChange,
}: {
    dateTime?: DateTime;
    onChange: (d: DateTime) => void;
}) {
    const [open, setOpen] = React.useState(false);
    const [isClient, setIsClient] = useState(false);
    const [today, setToday] = useState<DateTime | null>(null);

    useEffect(() => {
        setIsClient(true);
        setToday(DateTime.now().startOf("day"));
    }, []);

    // Display-only placeholder when undefined (today’s date)
    const displayDate = dateTime ?? today ?? undefined;
    const displayLabel =
        isClient && displayDate ? displayDate.toLocaleString(DateTime.DATE_SHORT) : "";

    return (
        <div className="flex">
            <Popover open={open} onOpenChange={setOpen}>
                <PopoverTrigger asChild>
                    <Button
                        className="w-full items-center justify-between font-normal"
                        variant="outline">
                        <CalendarIcon className="text-muted-foreground" />
                        <span
                            className={cn(
                                "leading-normal",
                                dateTime ? "text-foreground" : "text-muted-foreground"
                            )}>
                            {displayLabel}
                        </span>
                        <ChevronDownIcon className="text-muted-foreground" />
                    </Button>
                </PopoverTrigger>
                <PopoverContent align="start" className="w-auto overflow-hidden p-0">
                    {isClient && today && (
                        <Calendar
                            captionLayout="dropdown"
                            disabled={{ before: today.toJSDate() }}
                            mode="single"
                            selected={dateTime?.toJSDate()}
                            onSelect={(newDate) => {
                                if (!newDate) return;
                                // Only set on interaction
                                onChange(DateTime.fromJSDate(newDate).startOf("day"));
                                setOpen(false);
                            }}
                        />
                    )}
                </PopoverContent>
            </Popover>
        </div>
    );
}

function TimePicker({
    dateTime,
    onChange,
    className,
    intervalMins = 30,
}: {
    dateTime?: DateTime;
    onChange: (dt: DateTime) => void;
    className?: string;
    intervalMins?: number; // 30 by default
}) {
    const [now, setNow] = useState<DateTime | null>(null);
    const [today, setToday] = useState<DateTime | null>(null);

    useEffect(() => {
        const currentNow = DateTime.now();

        setNow(currentNow);
        setToday(currentNow.startOf("day"));
    }, []);

    const baseDate = dateTime ?? today ?? undefined;
    const totalSlots = Math.floor((24 * 60) / intervalMins);
    const isToday = baseDate && today ? baseDate.hasSame(today, "day") : false;

    const firstValidSlotIndex = useMemo(() => {
        if (!baseDate) return -1;
        const pivot = dateTime ? dateTime : isToday && now ? now : baseDate.startOf("day");

        return getFirstSlotIndexAtOrAfter(baseDate, pivot, intervalMins);
    }, [baseDate, dateTime, isToday, now, intervalMins]);

    const timeOptions = useMemo(() => {
        if (!baseDate) return [];
        const items: { label: string; value: number }[] = [];

        for (let i = 0; i < totalSlots; i++) {
            const slotTime = combineDateTime(baseDate, getTimeSlot(i, intervalMins));

            if (isToday && now && slotTime < now) continue;
            items.push({ label: slotTime.toLocaleString(DateTime.TIME_SIMPLE), value: i });
        }

        return items;
    }, [baseDate, isToday, now, totalSlots, intervalMins]);

    const hasAvailable = timeOptions.length > 0;

    const placeholderLabel = useMemo(() => {
        if (!baseDate) return "";
        if (!dateTime) {
            const pivot = isToday && now ? now : baseDate.startOf("day");
            const idx = getFirstSlotIndexAtOrAfter(baseDate, pivot, intervalMins);

            if (idx >= 0) {
                const dt = combineDateTime(baseDate, getTimeSlot(idx, intervalMins));

                return dt.toLocaleString(DateTime.TIME_SIMPLE);
            }

            return "N/A";
        }

        return dateTime.toLocaleString(DateTime.TIME_SIMPLE);
    }, [baseDate, dateTime, isToday, now, intervalMins]);

    const value =
        dateTime && firstValidSlotIndex >= 0
            ? firstValidSlotIndex.toString()
            : hasAvailable
              ? ""
              : "no-slot";

    const handleChange = (v: string) => {
        if (!baseDate) return;
        const idx = Number(v);
        const newTime = getTimeSlot(idx, intervalMins);

        onChange(combineDateTime(baseDate, newTime));
    };

    return (
        <Select disabled={!hasAvailable} value={value} onValueChange={handleChange}>
            <SelectTrigger className={cn("gap-2", className, !dateTime && "text-muted-foreground")}>
                <ClockIcon size={16} />
                <SelectValue className="text-sm" placeholder={placeholderLabel} />
            </SelectTrigger>
            <SelectContent>
                <SelectGroup>
                    {hasAvailable ? (
                        timeOptions.map((opt) => (
                            <SelectItem key={opt.value} value={opt.value.toString()}>
                                {opt.label}
                            </SelectItem>
                        ))
                    ) : (
                        <SelectItem disabled value="no-slot">
                            N/A
                        </SelectItem>
                    )}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}

interface DateTimePickerProps {
    dateTime: DateTimeValue;
    onChangeAction: (dt: DateTimeValue) => void;
    className?: string;
}

function getDefaultDateTime(today?: DateTime | null): DateTime | undefined {
    if (!today) return undefined;

    return getEarliestTimeSlot(today);
}

export function DateTimePicker({
    dateTime: dateTimeProp,
    onChangeAction,
    className,
}: DateTimePickerProps) {
    // Internal state is undefined until user interacts OR prop is provided.
    const [dateTime, setDateTime] = useState<DateTime | undefined>(() =>
        dateTimeProp ? parseDateTime(dateTimeProp) : undefined
    );

    // React to upstream prop changes
    useEffect(() => {
        if (dateTimeProp == null) {
            setDateTime(undefined);
        } else {
            setDateTime(parseDateTime(dateTimeProp));
        }
    }, [dateTimeProp]);

    // Emit RFC3339 with local offset on change (only when we have a concrete DateTime)
    useEffect(() => {
        if (dateTime) {
            const iso = dateTime.toISO({
                includeOffset: true,
                suppressMilliseconds: true,
            });

            onChangeAction(iso ?? undefined);
        } else {
            onChangeAction(undefined);
        }
    }, [dateTime, onChangeAction]);

    // Called by DatePicker (on interaction)
    const updateDate = (pickedDateStartOfDay: DateTime) => {
        // If user picks today, choose earliest slot >= now; otherwise first slot of that date (00:00).
        const next = getEarliestTimeSlot(pickedDateStartOfDay);

        setDateTime(next);
    };

    // Called by TimePicker (on interaction)
    const updateTime = (pickedDateTime: DateTime) => {
        // If there was no date yet, TimePicker uses today as baseDate, so this is complete.
        setDateTime(pickedDateTime);
    };

    return (
        <div className={cn("flex gap-4", className)}>
            <DatePicker dateTime={dateTime} onChange={updateDate} />
            <TimePicker className="w-full" dateTime={dateTime} onChange={updateTime} />
        </div>
    );
}

/* ————— Helpers ————— */

function getTimeSlot(index: number, intervalMins = 30): DateTime {
    const totalMinutes = index * intervalMins;
    const hours24 = Math.floor(totalMinutes / 60);
    const minutes = totalMinutes % 60;

    return DateTime.fromObject({ hour: hours24, minute: minutes });
}

function combineDateTime(date: DateTime, time: DateTime): DateTime {
    return date.set({
        hour: time.hour,
        minute: time.minute,
        second: 0,
        millisecond: 0,
    });
}

// First slot index at or after `pivot` (returns -1 if none)
function getFirstSlotIndexAtOrAfter(
    baseDate: DateTime,
    pivot: DateTime,
    intervalMins = 30
): number {
    const totalSlots = Math.floor((24 * 60) / intervalMins);

    for (let i = 0; i < totalSlots; i++) {
        const at = combineDateTime(baseDate, getTimeSlot(i, intervalMins));

        if (at >= pivot) return i;
    }

    return -1;
}

function getEarliestTimeSlot(forDate: DateTime): DateTime | undefined {
    const now = DateTime.now();
    const isToday = forDate.hasSame(now, "day");

    const intervalMins = 30; // keep your original interval
    const totalSlots = Math.floor((24 * 60) / intervalMins);

    for (let i = 0; i < totalSlots; i++) {
        const slot = getTimeSlot(i, intervalMins);
        const at = combineDateTime(forDate, slot);

        if (isToday && at < now) continue;

        return at;
    }

    return undefined; // e.g., no slots left today
}
