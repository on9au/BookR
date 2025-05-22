-- Add migration script here
ALTER TABLE time_slots
ALTER COLUMN student_bookable
SET
    NOT NULL;