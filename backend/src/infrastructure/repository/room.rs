//! Room repository module for the backend.
//!
//! Houses database queries and interactions related to the rooms table.

use std::sync::Arc;

use crate::infrastructure::models;

use super::QueryOptions;

/// Room repository struct.
///
/// This struct is responsible for interacting with the rooms table in the database.
#[derive(Debug)]
pub struct RoomRepository {
    db: Arc<sqlx::PgPool>,
}

impl RoomRepository {
    /// Creates a new instance of `RoomsRepository`.
    ///
    /// # Arguments
    /// - `db` - A reference to the database connection pool.
    ///
    /// # Returns
    /// A new instance of `RoomsRepository`.
    #[must_use]
    pub const fn new(db: Arc<sqlx::PgPool>) -> Self {
        Self { db }
    }

    /// Creates a new room in the database.
    ///
    /// # Arguments
    /// - `room` - A reference to the room object to be created.
    ///
    /// # Returns
    /// A result with the room ID if successful.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_room(&self, room: models::CreateRoom) -> anyhow::Result<i64> {
        let rec = sqlx::query!(
            r#"
            INSERT INTO rooms (name)
            VALUES ($1)
            RETURNING room_id
            "#,
            room.name,
        )
        .fetch_one(self.db.as_ref())
        .await?;

        Ok(rec.room_id)
    }

    /// Creates a new room with a specific ID in the database.
    ///
    /// Intended for use in testing.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to be created.
    /// - `room` - A reference to the room object to be created.
    ///
    /// # Returns
    /// A result indicating success or failure.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn create_room_with_id(
        &self,
        room_id: i64,
        room: models::CreateRoom,
    ) -> anyhow::Result<()> {
        sqlx::query!(
            r#"
            INSERT INTO rooms (room_id, name)
            VALUES ($1, $2)
            "#,
            room_id,
            room.name,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(())
    }

    /// Retrieves a room by its ID.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to be retrieved.
    ///
    /// # Returns
    /// A result containing the room if found, or an error if not.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_room_by_id(&self, room_id: i64) -> anyhow::Result<Option<models::Room>> {
        let room = sqlx::query_as!(
            models::Room,
            r#"
            SELECT room_id, name, created_at
            FROM rooms
            WHERE room_id = $1
            "#,
            room_id,
        )
        .fetch_optional(self.db.as_ref())
        .await?;

        Ok(room)
    }

    /// Retrieves all rooms from the database.
    ///
    /// # Returns
    /// A result containing a vector of all rooms.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn get_all_rooms(&self, options: QueryOptions) -> anyhow::Result<Vec<models::Room>> {
        let rooms = sqlx::query_as!(
            models::Room,
            r#"
            SELECT room_id, name, created_at
            FROM rooms
            LIMIT $1 OFFSET $2
            "#,
            options.limit,
            options.offset.unwrap_or(0),
        )
        .fetch_all(self.db.as_ref())
        .await?;

        Ok(rooms)
    }

    /// Updates a room in the database.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to be updated.
    /// - `room` - A reference to the room object with updated values.
    ///
    /// # Returns
    /// A result with a boolean indicating if the update was successful (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn update_room(
        &self,
        room_id: i64,
        room: models::UpdateRoom,
    ) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            UPDATE rooms
            SET name = COALESCE($1, name)
            WHERE room_id = $2
            "#,
            room.name,
            room_id,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }

    /// Deletes a room from the database.
    ///
    /// # Arguments
    /// - `room_id` - The ID of the room to be deleted.
    ///
    /// # Returns
    /// A result with a boolean indicating if the room was deleted (rows were affected).
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub async fn delete_room(&self, room_id: i64) -> anyhow::Result<bool> {
        let query = sqlx::query!(
            r#"
            DELETE FROM rooms
            WHERE room_id = $1
            "#,
            room_id,
        )
        .execute(self.db.as_ref())
        .await?;

        Ok(query.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::repository::test_utils::insert_test_room;
    use sqlx::PgPool;

    /// Test for creating a room in the database and retrieving it by ID.
    #[sqlx::test]
    async fn test_create_room(pool: PgPool) {
        let pool = Arc::new(pool);

        let repo = RoomRepository::new(pool);

        let room = models::CreateRoomBuilder::default()
            .name("Test Room".to_string())
            .build()
            .unwrap();

        let room_id = repo.create_room(room).await.unwrap();

        let fetched_room = repo.get_room_by_id(room_id).await.unwrap().unwrap();

        assert_eq!(fetched_room.room_id, room_id);
        assert_eq!(fetched_room.name, "Test Room");
    }

    /// Test for updating a room in the database.
    #[sqlx::test]
    async fn test_update_room(pool: PgPool) {
        let pool = Arc::new(pool);

        let repo = RoomRepository::new(pool.clone());

        let room_id = insert_test_room(pool).await;

        let updated_room = models::UpdateRoomBuilder::default()
            .name("Updated Room".to_string())
            .build()
            .unwrap();

        let updated = repo.update_room(room_id, updated_room).await.unwrap();

        assert!(updated);

        let fetched_room = repo.get_room_by_id(room_id).await.unwrap().unwrap();
        assert_eq!(fetched_room.name, "Updated Room");
    }

    /// Test for deleting a room from the database.
    #[sqlx::test]
    async fn test_delete_room(pool: PgPool) {
        let pool = Arc::new(pool);

        let repo = RoomRepository::new(pool.clone());

        let room_id = insert_test_room(pool).await;

        let deleted = repo.delete_room(room_id).await.unwrap();

        assert!(deleted);

        let fetched_room = repo.get_room_by_id(room_id).await.unwrap();
        assert!(fetched_room.is_none());
    }

    /// Test for retrieving all rooms from the database.
    #[sqlx::test]
    async fn test_get_all_rooms(pool: PgPool) {
        let pool = Arc::new(pool);

        let repo = RoomRepository::new(pool.clone());

        let room_id = insert_test_room(pool).await;

        let rooms = repo.get_all_rooms(QueryOptions::new()).await.unwrap();

        assert_eq!(rooms.len(), 1);
        assert_eq!(rooms[0].room_id, room_id);
    }
}
