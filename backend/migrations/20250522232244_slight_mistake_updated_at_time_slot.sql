-- Add migration script here
ALTER TABLE time_slots
ALTER COLUMN updated_at
SET
    DATA TYPE TIMESTAMPTZ;