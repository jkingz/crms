-- An Admin invites someone into their Workspace with an emailed link (#128). One row per link
-- sent: the SHA-256 of its token, never the token.
create table invites (
    token_hash bytea primary key check (length(token_hash) = 32),
    workspace_id bigint not null references workspaces on delete cascade,
    expires_at timestamptz not null
);

create index invites_workspace_id on invites (workspace_id);
