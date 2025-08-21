import { ChevronDownIcon } from "lucide-react";
import { Fragment } from "react";
import { useSession } from "next-auth/react";
import { signIn, signOut } from "next-auth/react";

import { Avatar, AvatarFallback, AvatarImage } from "@/components/ui/avatar";
import { Button } from "@/components/ui/button";
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";

type UserData = {
    name: string;
    email: string;
    image: string;
};

export default function UserMenu() {
    const { data: session } = useSession();

    const user = session?.user as UserData;

    const handleItemClick = (item: string) => {
        if (item === "signout") {
            signOut();
        }
    };

    return (
        <Fragment>
            {user ? (
                <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                        <Button
                            className="hover:bg-accent hover:text-accent-foreground h-9 px-2 py-0"
                            variant="ghost">
                            <Avatar className="h-7 w-7">
                                <AvatarImage alt={user.name} src={user.image} />
                                <AvatarFallback className="text-xs">
                                    {user.name
                                        .split(" ")
                                        .map((n) => n[0])
                                        .slice(0, 2)
                                        .join("")}
                                </AvatarFallback>
                            </Avatar>
                            <ChevronDownIcon className="ml-1 h-3 w-3" />
                            <span className="sr-only">User menu</span>
                        </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-56">
                        <DropdownMenuLabel>
                            <div className="flex flex-col space-y-1">
                                <p className="text-sm leading-none font-medium">{user.name}</p>
                                <p className="text-muted-foreground text-xs leading-none">
                                    {user.email}
                                </p>
                            </div>
                        </DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onClick={() => handleItemClick("profile")}>
                            Profile
                        </DropdownMenuItem>
                        {/* <DropdownMenuItem onClick={() => onItemClick?.("settings")}>
                    Settings
                </DropdownMenuItem>
                <DropdownMenuItem onClick={() => onItemClick?.("billing")}>
                    Billing
                </DropdownMenuItem> */}
                        <DropdownMenuSeparator />
                        <DropdownMenuItem onClick={() => handleItemClick("signout")}>
                            Sign out
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            ) : (
                <Button onClick={() => signIn()}>Sign In</Button>
            )}
        </Fragment>
    );
}
