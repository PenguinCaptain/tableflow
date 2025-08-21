import "@/styles/globals.css";
import { Metadata, Viewport } from "next";
import clsx from "clsx";

import { siteConfig } from "@/config/site";
import { fontSans } from "@/config/fonts";
import { Header } from "@/components/header";
import { Footer } from "@/components/footer";
import SessionProvider from "@/app/providers/session-provider";

import Providers from "./providers";

export const metadata: Metadata = {
    title: {
        default: siteConfig.name,
        template: `%s - ${siteConfig.name}`,
    },
    description: siteConfig.description,
    icons: {
        icon: "/favicon.svg",
    },
};

export const viewport: Viewport = {
    themeColor: [
        { media: "(prefers-color-scheme: light)", color: "white" },
        { media: "(prefers-color-scheme: dark)", color: "black" },
    ],
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
    return (
        <html suppressHydrationWarning lang="en">
            <head />
            <body
                className={clsx(
                    "bg-background text-foreground min-h-screen font-sans antialiased",
                    fontSans.variable
                )}>
                <Providers>
                    <SessionProvider>
                        <div className="relative flex h-screen flex-col">
                            <Header />
                            <main className="container mx-auto mt-[var(--ui-header-height)] max-w-7xl grow px-6 pt-4">
                                {children}
                            </main>
                            <Footer />
                        </div>
                    </SessionProvider>
                </Providers>
            </body>
        </html>
    );
}
