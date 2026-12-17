-- A User verifies their email with a link sent to it (#126). Until then they can't invite or pay.
-- Users from before this migration start unverified: nothing ever checked their address.
alter table users add column email_verified_at timestamptz;

-- One row per link sent: the SHA-256 of its token, never the token.
create table email_verifications (
    token_hash bytea primary key check (length(token_hash) = 32),
    user_id bigint not null references users on delete cascade,
    expires_at timestamptz not null
);

create index email_verifications_user_id on email_verifications (user_id);
