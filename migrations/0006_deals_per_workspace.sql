-- Deals per Workspace (#117). A Company's Open Deals and Pipeline Value are added up from its
-- open Deals from here on, so the figures the New Company form stored make way for Deals.

create table deals (
    id bigint generated always as identity primary key,
    workspace_id bigint not null,
    company_id text not null,
    name text not null check (length(name) between 1 and 120),
    value bigint not null check (value >= 0),
    phase text not null
        check (phase in ('Discovery', 'Evaluation', 'Procurement', 'Won', 'Lost')),
    close_date date not null,
    created_at timestamptz not null default now(),
    foreign key (workspace_id, company_id) references companies (workspace_id, id) on delete cascade
);

create index deals_company on deals (workspace_id, company_id);

-- Companies added with the form get the Deals it now creates, so their figures don't change:
-- Open Deals many Discovery Deals closing a week after the demo's today (2026-09-14), in equal
-- shares of Pipeline Value, the first taking the remainder. Form ids end in `-<n>`; the Demo
-- Workspace's built-in Companies get their Deals from the startup seed instead.
insert into deals (workspace_id, company_id, name, value, phase, close_date, created_at)
select c.workspace_id, c.id,
       (array['Platform rollout', 'Seat expansion', 'Security add-on', 'Analytics tier',
              'Multi-year renewal', 'Regional pilot', 'Data residency', 'Support upgrade',
              'API access', 'Training package'])[i % 10 + 1],
       case when i = 0 then c.pipeline_value - c.pipeline_value / k.n * (k.n - 1)
            else c.pipeline_value / k.n end,
       'Discovery', date '2026-09-21', c.created_at
from companies c
join workspaces w on w.id = c.workspace_id
-- A Pipeline Value with no Open Deals becomes one Deal, so no value is lost; Open Deals reads 1.
cross join lateral (
    select case when c.open_deals = 0 and c.pipeline_value > 0 then 1 else c.open_deals end as n
) k
cross join generate_series(0, k.n - 1) as i
where not w.demo or c.id ~ '-[0-9]+$'
order by c.workspace_id, c.id, i;

alter table companies drop column open_deals, drop column pipeline_value;
