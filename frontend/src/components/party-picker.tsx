import * as React from "react";
import { UserIcon } from "lucide-react";

import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select";
import { cn } from "@/lib/utils";

interface PartyPickerProps {
    partySize: number;
    setPartySize: (value: number) => void;
    className?: string;
}

export function PartyPicker({ partySize, setPartySize, className }: PartyPickerProps) {
    return (
        <div className="flex">
            <Select value={String(partySize)} onValueChange={(v) => setPartySize(Number(v))}>
                <SelectTrigger className={cn("gap-2", className)}>
                    <UserIcon size={16} />
                    <SelectValue className="text-sm" placeholder="Select party size" />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        {Array.from({ length: 10 }, (_, i) => {
                            const guests = i + 1;

                            return (
                                <SelectItem key={i} value={guests.toString()}>
                                    {guests} {guests === 1 ? "person" : "people"}
                                </SelectItem>
                            );
                        })}
                        <SelectItem value="11">Larger Party</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </div>
    );
}
