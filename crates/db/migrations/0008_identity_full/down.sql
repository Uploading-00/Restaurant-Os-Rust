DROP INDEX IF EXISTS users_restaurant_email_idx;
ALTER TABLE users DROP COLUMN IF EXISTS password_hash;
ALTER TABLE users DROP COLUMN IF EXISTS email;
