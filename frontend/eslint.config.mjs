import { defineConfig, globalIgnores } from "eslint/config";
import unusedImports from "eslint-plugin-unused-imports";
import _import from "eslint-plugin-import";
import typescriptEslint from "@typescript-eslint/eslint-plugin";
import globals from "globals";
import tsParser from "@typescript-eslint/parser";
import js from "@eslint/js";
import { FlatCompat } from "@eslint/eslintrc";

const compat = new FlatCompat({
    baseDirectory: import.meta.dirname,
    recommendedConfig: js.configs.recommended,
    allConfig: js.configs.all,
});

export default defineConfig([
    globalIgnores([
        ".now/*",
        "**/*.css",
        "**/.changeset",
        "**/dist",
        "src/graphql/*.ts",
        "esm/*",
        "public/*",
        "tests/*",
        "scripts/*",
        "**/*.config.js",
        "**/.DS_Store",
        "**/node_modules",
        "**/coverage",
        "**/.next",
        "**/build",
        "!**/.commitlintrc.cjs",
        "!**/.lintstagedrc.cjs",
        "!**/jest.config.js",
        "!**/plopfile.js",
        "!**/react-shim.js",
        "!**/tsup.config.ts",
    ]),
    {
        extends: compat.extends("next/core-web-vitals", "plugin:prettier/recommended"),

        plugins: {
            "unused-imports": unusedImports,
            "@typescript-eslint": typescriptEslint,
            // import: _import,
        },

        languageOptions: {
            globals: {
                ...Object.fromEntries(Object.entries(globals.browser).map(([key]) => [key, "off"])),
                ...globals.node,
            },

            parser: tsParser,
            ecmaVersion: "latest",
            sourceType: "module",

            parserOptions: {
                ecmaFeatures: {
                    jsx: true,
                },
            },
        },


        files: ["**/*.ts", "**/*.tsx"],

        rules: {
            "no-console": "warn",
            "react/prop-types": "off",
            "react/jsx-uses-react": "off",
            "react/react-in-jsx-scope": "off",
            "react-hooks/exhaustive-deps": "off",
            "jsx-a11y/click-events-have-key-events": "warn",
            "jsx-a11y/interactive-supports-focus": "warn",
            "prettier/prettier": "warn",
            "no-unused-vars": "off",
            "unused-imports/no-unused-vars": "off",
            "unused-imports/no-unused-imports": "warn",

            "@typescript-eslint/no-unused-vars": [
                "warn",
                {
                    args: "after-used",
                    ignoreRestSiblings: false,
                    argsIgnorePattern: "^_.*?$",
                },
            ],

            "import/order": [
                "warn",
                {
                    groups: [
                        "type",
                        "builtin",
                        "object",
                        "external",
                        "internal",
                        "parent",
                        "sibling",
                        "index",
                    ],

                    pathGroups: [
                        {
                            pattern: "~/**",
                            group: "external",
                            position: "after",
                        },
                    ],

                    "newlines-between": "always",
                },
            ],

            "react/self-closing-comp": "warn",

            "react/jsx-sort-props": [
                "warn",
                {
                    callbacksLast: true,
                    shorthandFirst: true,
                    noSortAlphabetically: false,
                    reservedFirst: true,
                },
            ],

            "padding-line-between-statements": [
                "warn",
                {
                    blankLine: "always",
                    prev: "*",
                    next: "return",
                },
                {
                    blankLine: "always",
                    prev: ["const", "let", "var"],
                    next: "*",
                },
                {
                    blankLine: "any",
                    prev: ["const", "let", "var"],
                    next: ["const", "let", "var"],
                },
            ],
        },
    },
]);
