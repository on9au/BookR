use bookr_backend::{domain, state::AppState};

#[tokio::main]
#[cfg(debug_assertions)] // dev only
async fn main() {
    use bookr_backend::init::dev_init;

    let app_state = dev_init()
        .await
        .expect("Failed to initialize application state");

    // Seed the database with initial data
    seed_database(&app_state).await;
}

async fn seed_database(app_state: &AppState) {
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
    if let Err(e) = app_state
        .user_admin_service
        .create_user(example_student_user)
        .await
    {
        eprintln!("Failed to insert student user: {}", e);
    }

    if let Err(e) = app_state
        .user_admin_service
        .create_user(example_admin_user)
        .await
    {
        eprintln!("Failed to insert admin user: {}", e);
    }
}

// Crash on run if binary is in release mode.
#[tokio::main]
#[cfg(not(debug_assertions))]
async fn main() -> ! {
    panic!("This binary is only for development purposes. It should not be run in production.");
}
