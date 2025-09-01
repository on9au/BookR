-- Add migration script here
CREATE INDEX IF NOT EXISTS idx_bookings_date ON bookings (date);
CREATE INDEX IF NOT EXISTS idx_bookings_user ON bookings (user_id);
CREATE INDEX IF NOT EXISTS idx_bookings_room ON bookings (room_id);
CREATE INDEX IF NOT EXISTS idx_bookings_status ON bookings (status);
CREATE INDEX IF NOT EXISTS idx_bookings_created_at ON bookings (created_at);
CREATE INDEX IF NOT EXISTS idx_bookings_updated_at ON bookings (updated_at);
-- Optional for text search:
CREATE INDEX IF NOT EXISTS idx_bookings_details_text ON bookings USING gin ((to_tsvector('simple', details::text)));
