-- What the journey gives, it gives once (ECONOMY.md 9.2, 2026-12-24).

-- A stage's coin is paid once an account. The row is claimed in the transaction that pays
-- (`Economy::pass_trial`), as a character's own pass is in `trials`; `stage` is the stage's
-- trial, `character_id` the character that was paid, by whose name a second one is told. No
-- `on delete`: nothing deletes an account or a character, and whoever builds that decides
-- here whether a stage may then be paid again.
create table journey_paid (
    account_id   bigint      not null references accounts(id),
    stage        text        not null,
    character_id bigint      not null references characters(id),
    paid_at      timestamptz not null default now(),
    primary key (account_id, stage)
);

-- A made thing of the starter kit stays with the character it was made for (`starter.rs`
-- marks it). The trigger keeps it in that character's inventory whatever code moves items,
-- as `worn_stays` does for what is worn (0009); the hub refuses in words before the
-- database has to.
alter table items add column starter boolean not null default false;

create function starter_stays() returns trigger language plpgsql as $$
begin
    if old.starter and new.holder_id is distinct from old.holder_id then
        raise exception 'item % came with its character', old.id using errcode = 'GM002';
    end if;
    return new;
end $$;

create trigger starter_stays before update of holder_id on items
    for each row execute function starter_stays();
