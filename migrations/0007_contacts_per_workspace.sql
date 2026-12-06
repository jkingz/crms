-- Contacts per Workspace (#118). Each Workspace's Contacts are read from here on every request;
-- the built-in Contacts are seeded into the Demo Workspace at startup.

create table contacts (
    id bigint generated always as identity primary key,
    workspace_id bigint not null,
    company_id text not null,
    name text not null check (length(name) between 1 and 120),
    title text not null,
    email text not null,
    phone text not null,
    foreign key (workspace_id, company_id) references companies (workspace_id, id) on delete cascade
);

create index contacts_company on contacts (workspace_id, company_id);
