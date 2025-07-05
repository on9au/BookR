use bookr_backend::{
    domain, infrastructure::repository::UserRepository, state::AppState,
};

#[tokio::main]
#[cfg(debug_assertions)] // dev only
async fn main() {
    use bookr_backend::init::dev_init;

    let (app_state, db) = dev_init()
        .await
        .expect("Failed to initialize application state");

    // Seed the database with initial data
    seed_database(&app_state, &db).await;
}

async fn seed_database(_app_state: &AppState, db: &sqlx::PgPool) {
    // create user repo
    let user_repo = UserRepository::new(db.clone());

    let example_student_user: domain::CreateUser = domain::CreateUser::new_unvalidated(
        "student".into(),
        "Student Test".to_string(),
        "student",
        domain::UserRole::Student,
    )
    .unwrap();

    let example_admin_user: domain::CreateUser = domain::CreateUser::new_unvalidated(
        "admin".into(),
        "Admin Test".to_string(),
        "admin",
        domain::UserRole::Admin,
    )
    .unwrap();

    // Insert into the database, ignoring errors (but logging them)
    if let Err(e) = user_repo.insert(example_student_user.into()).await {
        eprintln!("Failed to insert student user: {}", e);
    }

    if let Err(e) = user_repo.insert(example_admin_user.into()).await {
        eprintln!("Failed to insert admin user: {}", e);
    }
}

// Crash on run if binary is in release mode.
#[tokio::main]
#[cfg(not(debug_assertions))]
async fn main() -> ! {
    panic!("This binary is only for development purposes. It should not be run in production.");
}
