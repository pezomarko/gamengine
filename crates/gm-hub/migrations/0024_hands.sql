-- The hands follow the style, and the build has a number (MATRIX.md 25.2, 2026-12-24).
--
-- A build's number. Every write of a character's build raises it, whoever writes (the
-- change while it plays, the repair at entry, an operator's statement): the trigger does
-- it, so no code path can forget. A zone is told the number with the claim and with every
-- reading, applies a build only when its number is newer than the body's, and asks for
-- the build when a reading names a newer one: the zone and the hub cannot come to hold
-- two builds for longer than one message.
alter table characters add column build_seq bigint not null default 0;

create function build_counted() returns trigger language plpgsql as $$
begin
    if new.build is distinct from old.build then
        new.build_seq := old.build_seq + 1;
    end if;
    return new;
end $$;

create trigger build_counted before update of build on characters
    for each row execute function build_counted();

-- What a character held in its two hands in a class of control style, when a change of
-- build last took it out of that class ('gun': the first-person style, whose hands take
-- what shoots; 'other': the action and the classic styles, whose hands take anything but
-- a firearm). The change back puts the same things in the hands again, if the character
-- still carries them. A thing that is destroyed is forgotten with it; one that was sold
-- or stored is found not to be in the bag when it is wanted, and passed by.
create table hands_kept (
    character_id bigint not null references characters(id) on delete cascade,
    class        text   not null check (class in ('gun', 'other')),
    slot         text   not null check (slot in ('weapon', 'off')),
    item_id      bigint not null references items(id) on delete cascade,
    primary key (character_id, class, slot)
);
