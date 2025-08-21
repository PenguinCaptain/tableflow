"use client";

import QueryProvider from "./query-provider";
import ThemeProvider from "./theme-provider";
import MSWProvider from "./msw-provider";

export default function Providers({ children }: { children: React.ReactNode }) {
    return (
        <QueryProvider>
            <MSWProvider>
                <ThemeProvider>{children}</ThemeProvider>
            </MSWProvider>
        </QueryProvider>
    );
}
