-- Add migration script here
CREATE TYPE user_role AS ENUM ('student', 'admin');

CREATE TYPE booking_status AS ENUM (
    'pending',
    'approved',
    'denied',
    'cancelled',
    'admin_blocked'
);

CREATE TABLE
    users (
        user_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        password_hash TEXT NOT NULL,
        role user_role NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW (),
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    rooms (
        room_id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    conditions (
        condition_id TEXT PRIMARY KEY,
        description TEXT NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    bookings (
        booking_id TEXT PRIMARY KEY,
        user_id TEXT NOT NULL REFERENCES users (user_id),
        room_id TEXT NOT NULL REFERENCES rooms (room_id),
        date DATE NOT NULL,
        time_id TEXT NOT NULL,
        status booking_status NOT NULL,
        condition_id TEXT NOT NULL REFERENCES conditions (condition_id),
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW (),
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );