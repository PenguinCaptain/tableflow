let schema = "src/graphql/schema.graphql";
if (process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT){
    schema = process.env.NEXT_PUBLIC_GRAPHQL_ENDPOINT;
}

export default {
    schema,
    documents: ["src/**/*.{tsx,graphql,ts}"],
};
