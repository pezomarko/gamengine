-- The bandages an unbound character gets back at the dungeon's door (START.md 5, 2026-12-25):
-- as many as it has used and not been given again, so that what it hands to somebody else is
-- not made good to it. Counted when a bandage is used (`Economy::consume`), taken down when
-- some are given back (at the door, by a stage's refill). On the inventory's own row, which
-- both of them hold already: the character's row comes before it in the order of locks.
alter table holders add column bandages_used integer not null default 0
    check (bandages_used >= 0);
