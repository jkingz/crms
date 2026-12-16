-- A Deal added from the New Deal dialog has its own Owner and Win Probability (#123). Empty means
-- the Company's, as for every Deal so far.
alter table deals
    add column owner text,
    add column win_probability smallint check (win_probability between 0 and 100);
