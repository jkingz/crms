-- Failed Inbound Calls retry on a schedule (#154). `retry_at` is when the next scheduled attempt is
-- due: null once a Call is processed or out of attempts. A new Call gets one too, so a Call whose
-- first attempt never ran, or was cut off, is picked up as well.
alter table inbound_calls
    add column attempts integer not null default 0,
    add column retry_at timestamptz default now() + interval '15 minutes';

update inbound_calls set attempts = 1 where status <> 'received';
update inbound_calls set retry_at = null where status = 'processed';

create index inbound_calls_due on inbound_calls (retry_at) where retry_at is not null;
