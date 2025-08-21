import { SessionProvider as NextSessionProvider } from "next-auth/react";

import { auth } from "@/auth";

export default async function SessionProvider({ children }: { children: React.ReactNode }) {
    const session = await auth();

    return <NextSessionProvider session={session}>{children}</NextSessionProvider>;
}
