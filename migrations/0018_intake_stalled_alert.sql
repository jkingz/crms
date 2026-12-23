-- The alert for Inbound Calls that arrive but aren't processed (#155) is a Notification about the
-- Workspace's intake, not about a Company, so `company_id` can be null for it.
alter table inbound_calls add column processed_at timestamptz;
update inbound_calls set processed_at = received_at where status = 'processed';

alter table notifications
    add column intake_stalled boolean not null default false,
    alter column company_id drop not null,
    add constraint notifications_company_or_intake check (intake_stalled = (company_id is null));

-- One alert per incident: it is deleted when a Call is processed again.
create unique index notifications_intake_stalled on notifications (workspace_id) where intake_stalled;
