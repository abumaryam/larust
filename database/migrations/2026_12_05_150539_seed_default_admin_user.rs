use laravel::db::{self, AnyTransaction};
use laravel::hash;

pub async fn migrate(_tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let email = "admin@email.com";
    let existing = db::query!("SELECT id FROM users WHERE email = {email}")
        .select()
        .await?;

    if !existing.is_empty() {
        return Ok(());
    }

    let name = "Admin";
    let password = hash::make("password123").await?;
    let now = laravel::now();

    db::query!(
        "INSERT INTO users (name, email, email_verified_at, password, created_at, updated_at) \
         VALUES ({name}, {email}, {now}, {password}, {now}, {now})"
    )
    .insert()
    .await?;

    Ok(())
}
