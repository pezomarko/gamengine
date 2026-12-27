-- A character's home (HUB.md 3.12, 2026-12-27): the last zone it entered that stands behind
-- no door. Where two zones play one map (the valley on the land beside today's Town, both
-- under the map name `town`), a traveller sent to that map from another (the Dungeon's
-- taking home, a door) goes to the one of them it came from. Null: it has been nowhere, or
-- not since this column was added; the zone named is the zone gone to, as before.
alter table characters add column home_zone text;
