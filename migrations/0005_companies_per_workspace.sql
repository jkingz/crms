-- Companies and Owners per Workspace (#116). Each Workspace's Companies are read from here on
-- every request; the built-in Companies and Owners are seeded into the Demo Workspace at startup.

-- Rows still unassigned were added before any User existed. Until now every User saw them,
-- the demo included, so they go to the Demo Workspace, which keeps that view.
update companies set workspace_id = (select id from workspaces where demo)
where workspace_id is null;
alter table companies alter column workspace_id set not null;

-- Ids are unique within a Workspace, so two Workspaces can each have "acme-1".
alter table companies drop constraint companies_pkey;
alter table companies add primary key (workspace_id, id);

-- A Company's Segment and Stages, as their labels in display order, replace the single Segment
-- and Stage the New Company form stored.
alter table companies add column tags text[];
update companies set tags = array[segment, stage];
alter table companies
    alter column tags set not null,
    add check (cardinality(tags) >= 1),
    drop column segment,
    drop column stage;

-- The Activity Trend's 14 bars; the default is a new Company's.
alter table companies add column trend smallint[] not null
    default '{4,4,5,5,2,7,11,7,5,7,5,3,7,14}' check (cardinality(trend) = 14);

-- An Owner's Team, by its slug; Members who aren't in one have none.
alter table memberships add column team text
    check (team in ('strategic-aes', 'mid-market', 'sdr'));
