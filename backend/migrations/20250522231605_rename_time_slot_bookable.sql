-- Add migration script here
ALTER TABLE time_slots
RENAME COLUMN student_can_book TO student_bookable;