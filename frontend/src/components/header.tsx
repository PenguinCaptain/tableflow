"use client";

import { useState, useRef, useEffect } from "react";
import Link from "next/link";
import Image from "next/image";
import { usePathname } from "next/navigation";

import { siteConfig } from "@/config/site";
import UserMenu from "@/components/user-menu";

export function Header() {
    const [open, setOpen] = useState(false);
    const menuRef = useRef<HTMLDivElement>(null);

    const pathname = usePathname();
    const isSignInPage = pathname?.startsWith("/signin");
    const isSignUpPage = pathname?.startsWith("/signup");

    useEffect(() => {
        if (menuRef.current) {
            const links = menuRef.current.querySelectorAll("a");

            links.forEach((link) => link.addEventListener("click", () => setOpen(false)));
        }
    }, [open]);

    return (
        <header className="bg-background/75 fixed top-0 z-50 w-full border-b backdrop-blur-sm">
            <div className="container mx-auto flex h-full max-h-(--ui-header-height) min-h-(--ui-header-height) items-center justify-between gap-3 px-4 py-2 sm:px-6 lg:px-8">
                <div className="flex lg:flex-[1_1_33%]">
                    <Link href="/">
                        <Image
                            priority
                            alt="Logo"
                            className="h-10 w-auto"
                            height={120}
                            src="/logo-h.png"
                            width={600}
                        />
                    </Link>
                </div>
                <nav className="hidden items-center justify-end space-x-6 lg:flex lg:flex-[1_1_33%]">
                    {siteConfig.navItems.map(({ label, href }) => (
                        <Link
                            key={href}
                            className="text-sm font-medium hover:underline"
                            href={href}>
                            {label}
                        </Link>
                    ))}
                    {isSignInPage || isSignUpPage ? null : <UserMenu />}
                </nav>
                {/* <div className="flex lg:flex-[1_1_33%] justify-end">
          <Button asChild>
            <Link href="/book">Book Now</Link>
          </Button>
        </div> */}
                {/*
        <div className="lg:hidden">
          <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
              <Button variant="ghost" size="icon">
                <Menu />
              </Button>
            </DialogTrigger>
            <DialogContent className="p-4 pt-(--ui-header-height)" ref={menuRef}>
              <div className="flex items-center justify-between mb-4">
                <Image src="/logomd.png" alt="Logo" width={100} height={40} />
                <Button variant="ghost" size="icon" onClick={() => setOpen(false)}>
                  <X />
                </Button>
              </div>
              <nav className="flex flex-col gap-4">
                {navItems.map(({ label, href }) => (
                  <Link key={href} href={href} className="text-base font-medium">
                    {label}
                  </Link>
                ))}
                <Button asChild className="mt-4">
                  <Link href="/book">Book Now</Link>
                </Button>
              </nav>
            </DialogContent>
          </Dialog>
        </div>
        */}
            </div>
        </header>
    );
}
