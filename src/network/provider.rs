use anyhow::Result;

pub async fn start_provider(_stake: u64) -> Result<()> {
    println!("provider started (simulator mode)");
    Ok(())
}


