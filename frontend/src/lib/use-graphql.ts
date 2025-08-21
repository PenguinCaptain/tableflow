import request from "graphql-request";
import { type TypedDocumentNode } from "@graphql-typed-document-node/core";
import {
    InfiniteData,
    useInfiniteQuery,
    UseInfiniteQueryOptions,
    UseInfiniteQueryResult,
    useQuery,
    type UseQueryResult,
} from "@tanstack/react-query";

export function useGraphQL<TResult, TVariables>(
    document: TypedDocumentNode<TResult, TVariables>,
    ...[variables]: TVariables extends Record<string, never> ? [] : [TVariables]
): UseQueryResult<TResult> {
    const operationName = (document.definitions[0] as any)?.name?.value ?? "anonymous";

    return useQuery({
        queryKey: [operationName, variables],
        queryFn: async ({ queryKey }) => fetchGraphQL(document, queryKey[1]),
    });
}

export async function fetchGraphQL<TResult, TVariables>(
    document: TypedDocumentNode<TResult, TVariables>,
    variables?: TVariables
): Promise<TResult> {
    return request(
        process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT ?? "http://localhost:3000/graphql",
        document,
        variables ?? {}
    ) as TResult;
}

export function useInfiniteGraphQLQuery<
    TResult,
    TInfiniteResult extends InfiniteData<TResult>,
    TVariables,
    TPageParam,
>(
    document: TypedDocumentNode<TResult, TVariables>,
    getVariables: ({ pageParam }: { pageParam?: TPageParam }) => TVariables,
    options: Omit<
        UseInfiniteQueryOptions<TResult, Error, TInfiniteResult, unknown[], TPageParam>,
        "queryKey" | "queryFn"
    >
): UseInfiniteQueryResult<TInfiniteResult, Error> {
    const operationName = (document.definitions[0] as any)?.name?.value ?? "anonymous";

    // Important: include variables (excluding pagination cursor) in the query key
    // so that changes in inputs like filters/keyword trigger a reset/refetch.
    // We compute variables with an undefined pageParam to avoid the cursor being
    // part of the key, which would otherwise fragment the cache per page.
    const baseVariablesForKey = getVariables({ pageParam: undefined as TPageParam | undefined });

    return useInfiniteQuery({
        queryKey: [operationName, baseVariablesForKey],
        queryFn: ({ pageParam }) =>
            fetchGraphQL(document, getVariables({ pageParam: pageParam as TPageParam })),
        ...options,
    });
}
