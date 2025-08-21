import type { CodegenConfig } from "@graphql-codegen/cli";

import gqlConfig from "./graphql.config.mjs";

const scalars = {
    DateTime: "Date",
    Date: "string",
    Time: "string",
    URL: "string",
    DateTimeISO: "string",
};

const config: CodegenConfig = {
    ...gqlConfig,
    ignoreNoDocuments: true,
    generates: {
        "./src/graphql/": {
            preset: "client",
            plugins: [
                // {
                //     "typescript-validation-schema": {
                //         // scalarSchemas: {
                //         //     DateTime: "z.string()",
                //         //     Date: "z.string()",
                //         //     Time: "z.string()",
                //         //     URL: "z.string()",
                //         // },
                //         schema: "yup",
                //         useEnumTypeAsDefaultValue: true,
                //         namingConvention: {
                //             transformUnderscore: true,
                //         },
                //     },
                // },
            ],
            presetConfig: {
                fragmentMasking: { unmaskFunctionName: "getFragmentData" },
            },
            config: {
                strictScalars: true,
                scalars,
            },
        },

        "./src/graphql/validation.ts": {
            plugins: ["typescript-validation-schema"],
            config: {
                schema: "yup",
                useEnumTypeAsDefaultValue: true,
                importFrom: "@/graphql/graphql",
                namingConvention: {
                    transformUnderscore: true,
                },
                scalars,
            },
        },
        // "./schema.graphql": {
        //     plugins: ["schema-ast"],
        //     config: {
        //         includeDirectives: true,
        //     },
        // },
    },
};

export default config;
