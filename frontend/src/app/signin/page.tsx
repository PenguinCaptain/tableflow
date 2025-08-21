import { SigninForm } from "@/app/signin/signin-form";

export default async function Page({
    searchParams,
}: {
    searchParams: { callbackUrl: string | undefined; error: string | undefined };
}) {
    const params = await searchParams;

    return (
        <div className="flex h-full flex-col items-center justify-center p-6 md:p-10">
            <div className="w-full max-w-sm basis-2/3 md:max-w-3xl">
                <SigninForm callbackUrl={params.callbackUrl} error={params.error ?? ""} />
            </div>
        </div>
    );
}
