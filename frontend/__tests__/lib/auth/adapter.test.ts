import path from "path";

import { Pool } from "pg";
import dotenv from "dotenv";

import AuthAdapter from "@/lib/auth/adapter";

import { runBasicTests } from "./adapter";

dotenv.config({ path: path.join(process.cwd(), ".env.test") });

const { PG_USERNAME, PG_PASSWORD, PG_DATABASE } = process.env;

const DATABASE_URL = `postgres://${PG_USERNAME}:${PG_PASSWORD}@localhost:5432/${PG_DATABASE}`;

// Typed shapes for DB rows and mapped entities used by tests
type UserRow = {
    id: string;
    name: string;
    email: string;
    email_verified: string | Date | null;
    image: string | null;
};

type SessionRow = {
    id: string;
    user_id: string;
    session_token: string;
    expires: string | Date;
};

type AccountRow = {
    id: string;
    user_id: string;
    type: string;
    provider: string;
    provider_account_id: string;
    refresh_token: string | null;
    access_token: string | null;
    // BIGINT in Postgres comes back as string by default via pg
    expires_at: string | number | null;
    token_type: string | null;
    scope: string | null;
    session_state: string | null;
    id_token: string | null;
};

type VerificationTokenRow = {
    identifier: string;
    token: string;
    expires: string | Date;
};

type MappedUser = {
    id: string;
    name: string;
    email: string;
    image: string | null;
    emailVerified: Date | null;
};

type MappedSession = {
    userId: string;
    sessionToken: string;
    expires: Date;
};

type MappedAccount = {
    id: string;
    userId: string;
    type: string;
    provider: string;
    providerAccountId: string;
    refresh_token: string | null;
    access_token: string | null;
    expires_at: number | null;
    token_type: string | null;
    scope: string | null;
    session_state: string | null;
    id_token: string | null;
};

type MappedVerificationToken = {
    identifier: string;
    token: string;
    expires: Date;
};

function toNumberOrNull(value: string | number | null | undefined): number | null {
    if (value === null || value === undefined) return null;

    return typeof value === "string" ? Number(value) : (value as number);
}

// Simple Postgres pool for test DB access
const pool = new Pool({
    connectionString: DATABASE_URL,
});

async function queryOne<T = any>(sql: string, params: unknown[]): Promise<T | null> {
    const result = await pool.query(sql, params);

    if (result.rowCount && result.rows[0]) return result.rows[0] as T;

    return null;
}

function mapUserRow(row: UserRow | null): MappedUser | null {
    if (!row) return null;

    return {
        id: row.id,
        name: row.name,
        email: row.email,
        image: row.image ?? null,
        emailVerified: row.email_verified ? new Date(row.email_verified) : null,
    };
}

function mapSessionRow(row: SessionRow | null): MappedSession | null {
    if (!row) return null;

    return {
        userId: row.user_id,
        sessionToken: row.session_token,
        expires: new Date(row.expires),
    };
}

function mapAccountRow(row: AccountRow | null): MappedAccount | null {
    if (!row) return null;

    return {
        id: row.id,
        userId: row.user_id,
        type: row.type,
        provider: row.provider,
        providerAccountId: row.provider_account_id,
        refresh_token: row.refresh_token ?? null,
        access_token: row.access_token ?? null,
        // Convert BIGINT to number when present
        expires_at: toNumberOrNull(row.expires_at),
        token_type: row.token_type ?? null,
        scope: row.scope ?? null,
        session_state: row.session_state ?? null,
        id_token: row.id_token ?? null,
    };
}

function mapVerificationTokenRow(row: VerificationTokenRow | null): MappedVerificationToken | null {
    if (!row) return null;

    return {
        identifier: row.identifier,
        token: row.token,
        expires: new Date(row.expires),
    };
}

const db = {
    connect: async () => {
        // Ensure we can connect to DB before tests run
        await pool.query("select 1");
    },
    disconnect: async () => {
        await pool.end();
    },
    session: async (sessionToken: string): Promise<MappedSession | null> => {
        const row = await queryOne(
            "select id, user_id, session_token, expires from sessions where session_token = $1",
            [sessionToken]
        );

        return mapSessionRow(row);
    },
    user: async (id: string): Promise<MappedUser | null> => {
        const row = await queryOne(
            "select id, name, email, email_verified, image from users where id = $1",
            [id]
        );

        return mapUserRow(row);
    },
    account: async ({
        provider,
        providerAccountId,
    }: {
        provider: string;
        providerAccountId: string;
    }): Promise<MappedAccount | null> => {
        const row = await queryOne(
            `select id, user_id, type, provider, provider_account_id, refresh_token, access_token, expires_at, token_type, scope, session_state, id_token
             from accounts
             where provider = $1 and provider_account_id = $2`,
            [provider, providerAccountId]
        );

        return mapAccountRow(row);
    },
    verificationToken: async ({
        identifier,
        token,
    }: {
        identifier: string;
        token: string;
    }): Promise<MappedVerificationToken | null> => {
        const row = await queryOne(
            `select identifier, token, expires
             from verification_tokens
             where identifier = $1 and token = $2`,
            [identifier, token]
        );

        return mapVerificationTokenRow(row);
    },
};

runBasicTests({
    adapter: AuthAdapter,
    db,
});
