-- A stack in a trade, and what a pass paid (ECONOMY.md 6, START.md 5). Schema only: rows
-- that exist stay as they are.

-- What a trade wrote down of an item goes with the item. A trade that is over keeps its
-- rows, and without this one of them refused the delete of a stack's last unit: the kit
-- was used and came back for ever.
alter table trade_items drop constraint trade_items_item_id_fkey;
alter table trade_items add constraint trade_items_item_id_fkey
    foreign key (item_id) references items(id) on delete cascade;

-- What this pass gave this character: {"coin": 2, "kits": 3, "ammo": true}, written in the
-- pass's own transaction (`ladder::write_paid`). Null: no stage's pay was reckoned.
alter table trials add column paid jsonb;
