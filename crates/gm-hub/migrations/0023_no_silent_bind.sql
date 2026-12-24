-- The Warden's fall does not bind (START.md 3.2, 2026-12-24). From 0022 until this
-- migration the hub wrote the trial `rite` beside every `warden` a zone reported (an
-- interim rule, HUB.md 3.9): whoever was on the Warden's ledger was bound for good,
-- unasked, before any client let it change a build. Only the rite as an act writes a
-- `rite` from now on.
--
-- A `rite` the interim rule wrote stands in the same zone as a `warden` that a zone
-- reported: it goes, and the character's build is its own again (it keeps the Warden's
-- fall, and its Essence if one woke). What stays: the rite of before 0022 (its `warden`
-- is the migration's own row, zone `journey`), and an operator's (zone `play.sh`: the
-- stack's bots, `play.sh rite NAME FORM`).
delete from trials r using trials w
    where r.trial = 'rite' and w.character_id = r.character_id and w.trial = 'warden'
      and w.zone not in ('journey', 'play.sh') and r.zone = w.zone;

-- The rows the migrations gave (0021: the ladder's steps, zone `ladder`, and 0022: the
-- Warden's fall, the antechamber and the first blow, zone `journey`) said 0 seconds, and
-- a pass keeps the faster time: none could ever be recorded for them. No time is no
-- number: `least` passes a null by.
alter table trials alter column secs drop not null;
update trials set secs = null where secs = 0 and zone in ('ladder', 'journey');
