import NextAuth from "next-auth";
import GitHub from "next-auth/providers/github";
import Google from "next-auth/providers/google";
import Discord from "next-auth/providers/discord";
import Credentials from "next-auth/providers/credentials";
import { encode as defaultEncode } from "next-auth/jwt";
import { redirect } from "next/navigation";
import { z } from "zod";

import AuthAdapter from "./lib/auth/adapter";

const protectedRoutes = ["/book", "/profile"];

export const signInSchema = z.object({
    email: z
        .string({ required_error: "Email is required" })
        .min(1, {
            message: "Email is required",
        })
        .email("Invalid email address"),
    password: z
        .string({ required_error: "Password is required" })
        .min(1, {
            message: "Password is required",
        })
        .min(8, {
            message: "Password must be at least 8 characters",
        })
        .max(32, {
            message: "Password must be less than 32 characters",
        }),
});

const adapter = AuthAdapter;

export const { handlers, signIn, signOut, auth } = NextAuth({
    providers: [
        GitHub,
        Google,
        Discord,
        Credentials({
            credentials: {
                email: {},
                password: {},
            },

            authorize: async (credentials) => {
                let user = null;

                const { email, password } = await signInSchema.parseAsync(credentials);

                const userByEmail = await adapter.getUserByEmail?.(email);

                if (!userByEmail) {
                    return redirect("/signup");
                }
                const id = userByEmail?.id ?? "";

                user = await adapter.verifyUser?.({ id, password });

                if (!user) {
                    return null;
                }

                // return user object with their profile data
                return user;
            },
        }),
    ],
    adapter: adapter,
    pages: {
        signIn: "/signin",
    },

    jwt: {
        encode: async (params) => {
            if (params.token?.credentials) {
                const sessionToken = crypto.randomUUID();

                if (!params.token.userId) {
                    throw new Error("No user ID found in token");
                }

                const createdSession = await adapter?.createSession?.({
                    sessionToken: sessionToken,
                    userId: params.token.userId as string,
                    expires: new Date(Date.now() + 30 * 24 * 60 * 60 * 1000), //30 days
                });

                if (!createdSession) {
                    throw new Error("Failed to create session");
                }

                return sessionToken;
            }

            return defaultEncode(params);
        },
    },
    callbacks: {
        jwt: async ({ token, user, account }) => {
            if (account?.provider === "credentials") {
                token.credentials = true;
                token.userId = user?.id;
            }

            return token;
        },

        // jwt: async ({ token, user, account }) => {
        //     console.log("jwt callback");
        //     console.log("token", token);
        //     console.log("user", user);
        //     console.log("account", account);
        //     console.log("--------------------------------");

        //     return token;
        // },
        // session: async ({ session, token }) => {
        //     console.log("session callback");
        //     console.log("session", session);
        //     console.log("token", token);
        //     console.log("--------------------------------");

        //     return session;
        // },

        authorized: async ({ auth, request: { nextUrl } }) => {
            const isAuthorized = !!auth;

            for (const route of protectedRoutes) {
                if (nextUrl.pathname.startsWith(route)) {
                    return isAuthorized;
                }
            }

            return true;
        },
    },
    secret: process.env.AUTH_SECRET!,
});
