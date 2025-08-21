import { Adapter, AdapterAccount, AdapterAccountType, AdapterUser } from "next-auth/adapters";

import { fetchInternalGraphQL } from "@/lib/utils/gql-util";
import { FragmentType, getFragmentData } from "@/graphql";
import * as API from "@/lib/auth/api";
import { LinkAccountMutationVariables } from "@/graphql/graphql";

const fragmentToAdapterUser = (fragment: FragmentType<typeof API.UserFragment>): AdapterUser => {
    const result = getFragmentData(API.UserFragment, fragment);

    return {
        ...result,
        emailVerified: result.emailVerified ? new Date(result.emailVerified) : null,
    };
};

const fragmentToAdapterAccount = (
    fragment: FragmentType<typeof API.AccountFragment>
): AdapterAccount => {
    const result = getFragmentData(API.AccountFragment, fragment);

    const real = {
        ...result,
        userId: result.user.id,
        type: result.type as AdapterAccountType,
        scope: result.scope ?? undefined, //IDK why this is type sensitive
    };

    return real;
};

export interface LoginAdapter extends Adapter {
    verifyUser(credentials: { id: string; password: string }): Promise<AdapterUser | null>;
    setUserPassword(id: string, password: string): Promise<boolean>;
}

const AuthAdapter: LoginAdapter = {
    async createUser(user) {
        const { name, email, emailVerified, image } = user;
        const data = await fetchInternalGraphQL(API.CREATE_USER, {
            name,
            email,
            image,
            emailVerified,
        });

        return fragmentToAdapterUser(data.createUser);
    },

    async getUser(id) {
        const data = await fetchInternalGraphQL(API.GET_USER, { id });

        return data.user ? fragmentToAdapterUser(data.user) : null;
    },

    async getUserByEmail(email) {
        const data = await fetchInternalGraphQL(API.GET_USER_BY_EMAIL, { email });

        return data.userByEmail ? fragmentToAdapterUser(data.userByEmail) : null;
    },

    async getUserByAccount({ provider, providerAccountId }) {
        const data = await fetchInternalGraphQL(API.GET_USER_BY_ACCOUNT, {
            provider,
            providerAccountId,
        });

        return data.account?.user ? fragmentToAdapterUser(data.account.user) : null;
    },

    async updateUser(user) {
        const { id, name, email, emailVerified, image } = user;
        const data = await fetchInternalGraphQL(API.UPDATE_USER, {
            id,
            name,
            email,
            image,
            emailVerified,
        });

        return fragmentToAdapterUser(data.updateUser);
    },

    async deleteUser(id) {
        const data = await fetchInternalGraphQL(API.DELETE_USER, { id });

        return data.deleteUser ? fragmentToAdapterUser(data.deleteUser) : null;
    },

    async linkAccount(account) {
        const variable: LinkAccountMutationVariables = {
            type: account.type,
            userId: account.userId,
            provider: account.provider,
            providerAccountId: account.providerAccountId,
            refreshToken: account.refresh_token,
            accessToken: account.access_token,
            expiresAt: account.expires_at,
            tokenType: account.token_type,
            scope: account.scope,
            sessionState: account.session_state?.toString(),
            idToken: account.id_token,
        };
        const data = await fetchInternalGraphQL(API.LINK_ACCOUNT, variable);

        return fragmentToAdapterAccount(data.createAccount);
    },

    async unlinkAccount({ provider, providerAccountId }) {
        const data = await fetchInternalGraphQL(API.UNLINK_ACCOUNT, {
            provider,
            providerAccountId,
        });

        return data.deleteAccount ? fragmentToAdapterAccount(data.deleteAccount) : undefined;
    },

    async getAccount(providerAccountId, provider) {
        const data = await fetchInternalGraphQL(API.GET_ACCOUNT, { providerAccountId, provider });

        return data.account ? fragmentToAdapterAccount(data.account) : null;
    },

    async createSession(session) {
        const { sessionToken, userId, expires } = session;
        const data = await fetchInternalGraphQL(API.CREATE_SESSION, {
            sessionToken,
            userId,
            expires,
        });

        return {
            sessionToken: data.createSession.sessionToken,
            userId: data.createSession.user.id,
            expires: new Date(data.createSession.expires),
        };
    },

    async getSessionAndUser(sessionToken) {
        const data = await fetchInternalGraphQL(API.GET_SESSION_AND_USER, { sessionToken });

        if (!data.sessionByToken) return null;

        const user = fragmentToAdapterUser(data.sessionByToken.user);

        return {
            session: {
                sessionToken: data.sessionByToken.sessionToken,
                userId: user.id,
                expires: new Date(data.sessionByToken.expires),
            },
            user,
        };
    },

    async updateSession(session) {
        const { sessionToken, expires } = session;
        const data = await fetchInternalGraphQL(API.UPDATE_SESSION, {
            sessionToken,
            expires,
        });

        return {
            sessionToken: data.updateSession.sessionToken,
            expires: new Date(data.updateSession.expires),
            userId: data.updateSession.user.id,
        };
    },

    async deleteSession(sessionToken) {
        await fetchInternalGraphQL(API.DELETE_SESSION, { sessionToken });
    },

    async createVerificationToken(token) {
        const { identifier, token: tokenString, expires } = token;
        const data = await fetchInternalGraphQL(API.CREATE_VERIFICATION_TOKEN, {
            identifier,
            token: tokenString,
            expires,
        });

        return {
            identifier: data.createVerificationToken.identifier,
            token: data.createVerificationToken.token,
            expires: new Date(data.createVerificationToken.expires),
        };
    },

    async useVerificationToken({ identifier, token }) {
        try {
            const data = await fetchInternalGraphQL(API.USE_VERIFICATION_TOKEN, {
                identifier,
                token,
            });

            return {
                identifier: data.consumeVerificationToken.identifier,
                token: data.consumeVerificationToken.token,
                expires: new Date(data.consumeVerificationToken.expires),
            };
        } catch {
            return null;
        }
    },

    async verifyUser(credentials) {
        const { id, password } = credentials;
        const data = await fetchInternalGraphQL(API.VERIFY_USER, { id, password });

        return data.verifyUser ? fragmentToAdapterUser(data.verifyUser) : null;
    },

    async setUserPassword(id, password) {
        const data = await fetchInternalGraphQL(API.SET_USER_PASSWORD, { id, password });

        return data.setUserPassword;
    },
};

export default AuthAdapter;
