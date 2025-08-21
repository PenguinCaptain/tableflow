// components/Footer.tsx
import Image from "next/image";

export function Footer() {
    return (
        <footer className="bg-background max-h-(--ui-footer-height) border-t">
            <div className="container mx-auto flex h-full items-center justify-between gap-3 px-4 py-6 sm:px-6 lg:px-8">
                <Image
                    alt="Logo"
                    className="h-6 w-auto"
                    height={120}
                    src="/logo-h.png"
                    width={600}
                />
                <p className="text-muted-foreground text-sm">
                    &copy; 2025 OshinoP. All rights reserved.
                </p>
            </div>
        </footer>
    );
}
