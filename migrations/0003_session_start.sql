-- When each session began, so a session ends 30 days after sign-in however often it is used.
-- Existing rows count as starting now.
alter table sessions add column created_at timestamptz not null default now();

-- Expired rows are deleted on each sign-in; this keeps that delete cheap.
create index sessions_expires_at on sessions (expires_at);
