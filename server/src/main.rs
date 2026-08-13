#[rocket::main]
async fn main() -> anyhow::Result<()> {
    server::build_rocket()
        .await?
        .launch()
        .await?;

    Ok(())
}
