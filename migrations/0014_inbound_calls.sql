-- A voice agent's ended phone call, saved as it arrived before anything processes it (#152), so
-- no Call is lost when a later step fails. Not an Activity: processing turns one into a Call
-- Activity. Later steps add statuses past `received`.
create table inbound_calls (
    id bigint generated always as identity primary key,
    workspace_id bigint not null references workspaces on delete cascade,
    payload jsonb not null,
    status text not null default 'received' check (status in ('received')),
    received_at timestamptz not null default now()
);

create index inbound_calls_newest on inbound_calls (workspace_id, received_at desc);
