-- Workspaces keep each team's data apart (ADR 0005). Pages still show the built-in data; later
-- migrations move each kind of row into its Workspace.

create table workspaces (
    id bigint generated always as identity primary key,
    name text not null check (length(name) between 1 and 120),
    -- The read-only Demo Workspace the landing page's demo button signs visitors into.
    demo boolean not null default false,
    created_at timestamptz not null default now()
);

create unique index workspaces_one_demo on workspaces (demo) where demo;

-- Which Users belong to which Workspaces, and as what.
create table memberships (
    workspace_id bigint not null references workspaces on delete cascade,
    user_id bigint not null references users on delete cascade,
    role text not null check (role in ('admin', 'member')),
    created_at timestamptz not null default now(),
    primary key (workspace_id, user_id)
);

create index memberships_user_id on memberships (user_id);

insert into workspaces (name, demo) values ('Demo Workspace', true);

-- Every User who signed up before Workspaces gets one, as its Admin, like a new sign-up does.
-- The Demo User instead becomes a Member of the Demo Workspace.
do $$
declare
    u record;
    w bigint;
begin
    for u in select id, name from users where email <> 'demo@crms.invalid' order by id loop
        insert into workspaces (name) values (u.name || '''s Workspace') returning id into w;
        insert into memberships (workspace_id, user_id, role) values (w, u.id, 'admin');
    end loop;
end
$$;

insert into memberships (workspace_id, user_id, role)
select w.id, u.id, 'member'
from users u, workspaces w
where u.email = 'demo@crms.invalid' and w.demo;

-- The Workspace a session is looking at. Existing sessions look at their User's only Workspace.
alter table sessions add column workspace_id bigint references workspaces on delete cascade;
update sessions s set workspace_id = m.workspace_id from memberships m where m.user_id = s.user_id;
delete from sessions where workspace_id is null;
alter table sessions alter column workspace_id set not null;

-- Companies added under ADR 0003 were seen by every User. They move into the Workspace of the
-- earliest User, so nothing is lost; with no Users yet there is no such Workspace and they stay
-- unassigned.
-- shortcut: nullable until Companies per Workspace (#116) writes it on every insert.
alter table companies add column workspace_id bigint references workspaces on delete cascade;
update companies set workspace_id = (
    select m.workspace_id from users u join memberships m on m.user_id = u.id
    where u.email <> 'demo@crms.invalid'
    order by u.created_at, u.id limit 1
);
