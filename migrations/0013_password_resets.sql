-- A User who forgot their password sets a new one with a link sent to their email (#127).
-- One row per link sent: the SHA-256 of its token, never the token. Kept apart from
-- email_verifications so a verify link can never reset a password.
create table password_resets (
    token_hash bytea primary key check (length(token_hash) = 32),
    user_id bigint not null references users on delete cascade,
    expires_at timestamptz not null
);

create index password_resets_user_id on password_resets (user_id);
