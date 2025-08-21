"use server";

import { AuthError } from "next-auth";
import { redirect } from "next/navigation";

import { signIn } from "@/auth";
import { Result, ok, err } from "@/types";

const SIGNIN_ERROR_URL = "/signin";

async function signInWithCallback(
    provider: string,
    callbackUrl: string,
    formData?: Record<string, any>
) {
    try {
        await signIn(provider, {
            redirectTo: callbackUrl ?? "",
            ...formData,
        });
    } catch (error) {
        if (error instanceof AuthError) {
            const queryParams = new URLSearchParams();

            queryParams.set("error", error.type);
            queryParams.set("callbackUrl", callbackUrl);

            return redirect(`${SIGNIN_ERROR_URL}?${queryParams.toString()}`);
        }

        throw error;
    }
}

type SignInError = { field: "email" | "password"; message: string };

async function signInWithEmailPassword(
    email: string,
    password: string,
    callbackUrl: string
): Promise<Result<void, SignInError>> {
    try {
        await signIn("credentials", { redirectTo: callbackUrl ?? "", email, password });

        return ok(undefined);
    } catch (error) {
        if (error instanceof AuthError) {
            if (error.type === "CredentialsSignin") {
                return err({ field: "password", message: "Invalid email or password" });
            }

            const params = new URLSearchParams();

            params.set("email", email);
            if (callbackUrl) params.set("callbackUrl", callbackUrl);

            return redirect(`/signup?${params.toString()}`);
        }

        throw error;
    }
}

export { signInWithEmailPassword, signInWithCallback as signIn };
