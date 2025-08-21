"use server";

import { AuthError } from "next-auth";
import { redirect } from "next/navigation";

import { signIn as signInAuth } from "@/auth";
import { fetchInternalGraphQL } from "@/lib/utils/gql-util";
import * as API from "@/lib/auth/api";
import { getFragmentData } from "@/graphql";
import { Result, ok, err } from "@/types";

type SignupError = { field: "email" | "password" | "name"; message: string };

async function signUp(
    values: { name: string; email: string; password: string },
    callbackUrl: string | undefined
): Promise<Result<void, SignupError>> {
    const { name, email, password } = values;

    try {
        const existing = await fetchInternalGraphQL(API.GET_USER_BY_EMAIL, { email });

        if (existing.userByEmail) {
            return err({ field: "email", message: "An account with this email already exists" });
        }

        const created = await fetchInternalGraphQL(API.CREATE_USER, {
            name,
            email,
            image: null as unknown as string | undefined,
            emailVerified: null as unknown as Date | undefined,
        });

        const user = getFragmentData(API.UserFragment, created.createUser);

        const userId = user.id;

        const passwordSet = await fetchInternalGraphQL(API.SET_USER_PASSWORD, {
            id: userId,
            password,
        });

        if (!passwordSet.setUserPassword) {
            return err({ field: "password", message: "Failed to set password. Please try again." });
        }

        await signInAuth("credentials", { redirectTo: callbackUrl ?? "", email, password });

        return ok(undefined);
    } catch (error) {
        if (error instanceof AuthError) {
            const params = new URLSearchParams();

            params.set("error", error.type);
            params.set("callbackUrl", callbackUrl ?? "");

            return redirect(`/signup?${params.toString()}`);
        }

        throw error;
    }
}

export { signUp };
