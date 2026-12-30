-- Activity of the connected player on a borrowed game. Leave existing
-- entries undated until Steam returns them on the next family read.
ALTER TABLE steam_family_app ADD COLUMN last_played_at INTEGER;
ALTER TABLE steam_family_app ADD COLUMN playtime_minutes INTEGER;
