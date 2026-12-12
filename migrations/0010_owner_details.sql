-- What an Owner Profile shows about a Member (#121). Empty falls back to their role and the email
-- they sign in with; only the Demo Workspace's seed fills these so far.
alter table memberships
    add column title text,
    add column contact_email text,
    add column phone text;
