-- Users and their sign-in sessions (ADR 0003).

create table users (
    id bigint generated always as identity primary key,
    name text not null check (length(name) between 1 and 80),
    -- Stored lower case, so the unique index is case-insensitive.
    email text not null unique check (email = lower(email)),
    -- Argon2id PHC string; never the password itself.
    password_hash text not null,
    created_at timestamptz not null default now()
);

-- One row per signed-in browser: the SHA-256 of the session token, never the token.
create table sessions (
    token_hash bytea primary key check (length(token_hash) = 32),
    user_id bigint not null references users on delete cascade,
    expires_at timestamptz not null
);

create index sessions_user_id on sessions (user_id);
