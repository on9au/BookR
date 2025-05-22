-- Add migration script here
ALTER TABLE time_slots
ADD COLUMN IF NOT EXISTS student_can_book BOOLEAN DEFAULT FALSE;