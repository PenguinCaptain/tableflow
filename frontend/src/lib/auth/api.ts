import { graphql } from "@/graphql";

export const UserFragment = graphql(`
    fragment User on User {
        id
        name
        email
        image
        emailVerified
    }
`);

export const AccountFragment = graphql(`
    fragment Account on Account {
        id
        type
        user {
            id
        }
        provider
        providerAccountId
        refreshToken
        accessToken
        expiresAt
        tokenType
        scope
        sessionState
        idToken
    }
`);

export const CREATE_USER = graphql(`
    mutation CreateUser($name: String, $email: String!, $image: String, $emailVerified: DateTime) {
        createUser(
            input: { name: $name, email: $email, image: $image, emailVerified: $emailVerified }
        ) {
            ...User
        }
    }
`);

export const GET_USER = graphql(`
    query GetUser($id: ID!) {
        user(id: $id) {
            ...User
        }
    }
`);

export const GET_USER_BY_EMAIL = graphql(`
    query GetUserByEmail($email: String!) {
        userByEmail(email: $email) {
            ...User
        }
    }
`);

export const GET_USER_BY_ACCOUNT = graphql(`
    query GetUserByAccount($provider: String!, $providerAccountId: String!) {
        account(provider: $provider, providerAccountId: $providerAccountId) {
            user {
                ...User
            }
        }
    }
`);

export const UPDATE_USER = graphql(`
    mutation UpdateUser(
        $id: ID!
        $name: String
        $email: String
        $image: String
        $emailVerified: DateTime
    ) {
        updateUser(
            id: $id
            input: { name: $name, email: $email, image: $image, emailVerified: $emailVerified }
        ) {
            ...User
        }
    }
`);

export const DELETE_USER = graphql(`
    mutation DeleteUser($id: ID!) {
        deleteUser(id: $id) {
            ...User
        }
    }
`);

export const LINK_ACCOUNT = graphql(`
    mutation LinkAccount(
        $type: String!
        $userId: ID!
        $provider: String!
        $providerAccountId: String!
        $refreshToken: String
        $accessToken: String
        $expiresAt: Int
        $tokenType: String
        $scope: String
        $sessionState: String
        $idToken: String
    ) {
        createAccount(
            input: {
                type: $type
                userId: $userId
                provider: $provider
                providerAccountId: $providerAccountId
                refreshToken: $refreshToken
                accessToken: $accessToken
                expiresAt: $expiresAt
                tokenType: $tokenType
                scope: $scope
                sessionState: $sessionState
                idToken: $idToken
            }
        ) {
            ...Account
        }
    }
`);

export const UNLINK_ACCOUNT = graphql(`
    mutation UnlinkAccount($provider: String!, $providerAccountId: String!) {
        deleteAccount(provider: $provider, providerAccountId: $providerAccountId) {
            ...Account
        }
    }
`);

export const GET_ACCOUNT = graphql(`
    query GetAccount($providerAccountId: String!, $provider: String!) {
        account(providerAccountId: $providerAccountId, provider: $provider) {
            ...Account
        }
    }
`);

export const CREATE_SESSION = graphql(`
    mutation CreateSession($sessionToken: String!, $userId: ID!, $expires: DateTime!) {
        createSession(input: { sessionToken: $sessionToken, userId: $userId, expires: $expires }) {
            sessionToken
            expires
            user {
                id
            }
        }
    }
`);

export const GET_SESSION_AND_USER = graphql(`
    query GetSessionAndUser($sessionToken: String!) {
        sessionByToken(sessionToken: $sessionToken) {
            sessionToken
            expires
            user {
                ...User
            }
        }
    }
`);

export const UPDATE_SESSION = graphql(`
    mutation UpdateSession($sessionToken: String!, $expires: DateTime) {
        updateSession(sessionToken: $sessionToken, input: { expires: $expires }) {
            sessionToken
            expires
            user {
                id
            }
        }
    }
`);

export const DELETE_SESSION = graphql(`
    mutation DeleteSession($sessionToken: String!) {
        deleteSession(sessionToken: $sessionToken) {
            sessionToken
        }
    }
`);

export const CREATE_VERIFICATION_TOKEN = graphql(`
    mutation CreateVerificationToken($identifier: String!, $token: String!, $expires: DateTime!) {
        createVerificationToken(
            input: { identifier: $identifier, token: $token, expires: $expires }
        ) {
            identifier
            token
            expires
        }
    }
`);

export const USE_VERIFICATION_TOKEN = graphql(`
    mutation UseVerificationToken($identifier: String!, $token: String!) {
        consumeVerificationToken(identifier: $identifier, token: $token) {
            identifier
            token
            expires
        }
    }
`);

export const VERIFY_USER = graphql(`
    query VerifyUser($id: ID!, $password: String!) {
        verifyUser(id: $id, password: $password) {
            ...User
        }
    }
`);

export const SET_USER_PASSWORD = graphql(`
    mutation SetUserPassword($id: ID!, $password: String!) {
        setUserPassword(id: $id, password: $password)
    }
`);
