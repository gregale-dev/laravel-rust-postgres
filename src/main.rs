use laravel::{Application, db, prelude::*};
use serde_json::{Value, json};
use std::process::ExitCode;

fn main() -> ExitCode {
    Application::configure()
        .with_migrations(db::migrations!("database/migrations"))
        .with_routing(|routing, _| {
            routing.api(|routes| {
                routes.get("/version", version);
                routes.post("/markers", write_marker);
                routes.get("/markers", read_marker);
            }).health("/up");
        })
        .run()
}

async fn version() -> Json<Value> {
    Json(json!({
        "framework": "Laravel Rust",
        "version": laravel::VERSION,
        "migration_credential_visible": std::env::var_os("MIGRATION_DATABASE_URL").is_some()
    }))
}

async fn write_marker() -> laravel::Result<(StatusCode, Json<Value>)> {
    let rows = db::query!("INSERT INTO markers DEFAULT VALUES RETURNING id").select().await?;
    let id: i64 = rows[0].try_get("id")?;
    Ok((StatusCode::CREATED, Json(json!({"id": id}))))
}

async fn read_marker() -> laravel::Result<Json<Value>> {
    let rows = db::query!("SELECT id FROM markers ORDER BY id DESC LIMIT 1").select().await?;
    let id = rows.first().map(|row| row.try_get::<i64>("id")).transpose()?;
    Ok(Json(json!({"id": id})))
}
