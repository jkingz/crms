-- What users change; the built-in sample Companies, Owners and Notifications stay in the code (ADR 0002).

-- Companies added with the New Company form, holding the form's values after validation.
create table companies (
    id text primary key,
    name text not null,
    segment text not null,
    stage text not null,
    owner text not null,
    open_deals integer not null check (open_deals >= 0),
    pipeline_value bigint not null check (pipeline_value >= 0),
    win_probability smallint not null check (win_probability between 0 and 100),
    interaction_date date not null,
    interaction_type text not null,
    logo_type text,
    logo bytea,
    created_at timestamptz not null default now(),
    check ((logo_type is null) = (logo is null))
);

-- Notifications the Current User has read, by their place in the built-in list.
create table read_notifications (
    position smallint primary key check (position >= 0)
);
