import { SignupForm } from "@/app/signup/signup-form";

export default async function Page({
    searchParams,
}: {
    searchParams: { email: string; callbackUrl: string | undefined };
}) {
    const params = await searchParams;

    return (
        <div className="flex h-full flex-col items-center justify-center p-6 md:p-10">
            <div className="w-full max-w-sm basis-4/5 md:max-w-3xl">
                <SignupForm callbackUrl={params.callbackUrl} defaultEmail={params.email} />
            </div>
        </div>
    );
}
