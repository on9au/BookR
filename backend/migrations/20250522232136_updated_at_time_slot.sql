-- Add migration script here
ALTER TABLE time_slots
ADD COLUMN IF NOT EXISTS updated_at TIMESTAMP DEFAULT NOW () NOT NULL;