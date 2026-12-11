-- Notifications per Workspace (#120), read per User. The built-in Notifications are seeded into the
-- Demo Workspace at startup.

create table notifications (
    id bigint generated always as identity primary key,
    workspace_id bigint not null,
    company_id text not null,
    -- An Owner name; alerts have none.
    actor text,
    message text not null,
    quote text,
    -- The label shown, such as '2m ago'; real times come when CRMS raises Notifications (M24).
    time text not null,
    created_at timestamptz not null default now(),
    foreign key (workspace_id, company_id) references companies (workspace_id, id) on delete cascade
);

create index notifications_company on notifications (workspace_id, company_id);

-- The old marks were shared by every User and named a place in the built-in list: nothing to keep.
drop table read_notifications;

create table read_notifications (
    user_id bigint not null references users on delete cascade,
    notification_id bigint not null references notifications on delete cascade,
    primary key (user_id, notification_id)
);

create index read_notifications_notification on read_notifications (notification_id);
