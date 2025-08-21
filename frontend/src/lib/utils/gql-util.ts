"use server";

import { request } from "graphql-request";
import { TypedDocumentNode } from "msw/lib/core/graphql";

// Server-side internal GraphQL fetcher with shared secret header
export async function fetchInternalGraphQL<TResult, TVariables>(
    document: TypedDocumentNode<TResult, TVariables>,
    variables?: TVariables
): Promise<TResult> {
    const endpoint = process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT ?? "http://localhost:3000/graphql";
    const secret = process.env.INTERNAL_AUTH_SECRET ?? "";

    return request(endpoint, document, variables ?? {}, {
        "x-internal-auth": secret,
    }) as TResult;
}
