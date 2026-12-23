-- What processing made of an Inbound Call (#153): an LLM reads the transcript, and the Call is
-- `processed`, with the summary and next step it gave, or `failed`, with a reason the Intake page
-- shows.
alter table inbound_calls drop constraint inbound_calls_status_check;
alter table inbound_calls add constraint inbound_calls_status_check
    check (status in ('received', 'processed', 'failed'));
alter table inbound_calls add column summary text, add column next_step text, add column error text;
