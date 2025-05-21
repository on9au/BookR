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
        room_id INT PRIMARY KEY,
        name TEXT NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    conditions (
        condition_id INT PRIMARY KEY,
        description TEXT NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    bookings (
        booking_id INT PRIMARY KEY,
        user_id TEXT NOT NULL REFERENCES users (user_id),
        room_id INT NOT NULL REFERENCES rooms (room_id),
        date DATE NOT NULL,
        time_id INT NOT NULL REFERENCES time_slots (time_id),
        status booking_status NOT NULL,
        condition_id TEXT NOT NULL REFERENCES conditions (condition_id),
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW (),
        updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );

CREATE TABLE
    time_slots (
        time_id INT PRIMARY KEY,
        name TEXT NOT NULL,
        start_time TIME NOT NULL,
        end_time TIME NOT NULL,
        created_at TIMESTAMPTZ NOT NULL DEFAULT NOW ()
    );