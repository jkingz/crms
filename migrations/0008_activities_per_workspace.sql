-- Activities per Workspace (#119). Each Workspace's Activities are read from here on every
-- request; the built-in Activities are seeded into the Demo Workspace at startup. A Company's
-- Last Interaction is its newest Activity, or the one the New Company form stored if it has none.

create table activities (
    id bigint generated always as identity primary key,
    workspace_id bigint not null,
    company_id text not null,
    kind text not null check (kind in ('Call', 'Email', 'Meeting', 'Note')),
    label text not null,
    date date not null,
    created_at timestamptz not null default now(),
    foreign key (workspace_id, company_id) references companies (workspace_id, id) on delete cascade
);

create index activities_company on activities (workspace_id, company_id, date desc);
