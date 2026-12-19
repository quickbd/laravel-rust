use laravel::console::{Console, command};

use crate::jobs::DemoBrokenJob;

/// Class 29 demo: ইচ্ছা করে ব্যর্থ job queue-তে পাঠানো (retry/failed দেখতে)।
#[command("demo:broken-job")]
pub async fn demo_broken_job(console: &mut Console) -> laravel::Result<()> {
    let id = DemoBrokenJob.dispatch().await?;
    console.info(format!("DemoBrokenJob dispatched: {id}"));
    Ok(())
}
