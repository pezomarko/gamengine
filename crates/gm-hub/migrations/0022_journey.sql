-- The journey (START.md 5, 2026-12-23). The Warden's fall is its own trial (`warden`)
-- and the rite is the act that binds a build: a character is bound when it has the
-- trial `rite`, and nothing else says so. Whoever passed the rite of before felled the
-- Warden, and is bound: it keeps the rite and gains the steps the journey's map shows
-- behind it. Whoever has played has landed its first blow.
insert into trials (character_id, trial, zone, secs)
    select t.character_id, s.trial, 'journey', 0
    from trials t cross join (values ('warden'), ('antechamber'), ('arrival')) as s (trial)
    where t.trial = 'rite'
on conflict do nothing;
insert into trials (character_id, trial, zone, secs)
    select c.id, 'arrival', 'journey', 0 from characters c where c.play_seconds > 0
on conflict do nothing;

-- The starter kit (START.md 4): when a character was given it (granted once), and
-- whether the firearm of the FPS mode came with it or after it. A bound character is
-- past the start: it is marked as served and given nothing.
alter table characters add column starter_at timestamptz;
alter table characters add column starter_fps boolean not null default false;
update characters c set starter_at = now()
    where exists (select 1 from trials t where t.character_id = c.id and t.trial = 'rite');
