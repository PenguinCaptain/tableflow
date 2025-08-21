-- Your SQL goes here

CREATE TABLE users (
  id               UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
  name             TEXT        NOT NULL,
  -- email            CITEXT      NOT NULL UNIQUE,
  email            TEXT        NOT NULL,
  password_hash    TEXT,
  email_verified   TIMESTAMPTZ,
  image            TEXT,
  created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE accounts (
  id                  UUID    PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id             UUID    NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  type                TEXT    NOT NULL,
  provider            TEXT    NOT NULL,
  provider_account_id TEXT    NOT NULL,
  refresh_token       TEXT,
  access_token        TEXT,
  expires_at          BIGINT,
  token_type          TEXT,
  scope               TEXT,
  session_state       TEXT,
  id_token            TEXT,
  created_at          TIMESTAMPTZ NOT NULL DEFAULT now()
  -- UNIQUE(provider, provider_account_id)
);

CREATE TABLE sessions (
  id             UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
  user_id        UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  -- session_token  TEXT        NOT NULL UNIQUE,
  session_token  TEXT        NOT NULL,
  expires        TIMESTAMPTZ NOT NULL,
  created_at     TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE verification_tokens (
  identifier TEXT        NOT NULL,
  token      TEXT        NOT NULL,
  expires    TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  PRIMARY KEY(identifier, token)
);