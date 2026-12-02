use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE TABLE markers (id BIGSERIAL PRIMARY KEY)")
        .statement().await?;
    Ok(())
}
