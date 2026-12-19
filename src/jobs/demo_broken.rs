use laravel::queue::{Queueable, job};

// Class 29: ইচ্ছা করে ব্যর্থ হওয়া demo job — retry আর failed_jobs
// table নিজের চোখে দেখার জন্য। আসল কাজে এমন job লেখা হয় না।
#[derive(Queueable)]
pub struct DemoBrokenJob;

#[job(name = "demo.broken", tries = 2, backoff = 5.seconds())]
impl DemoBrokenJob {
    async fn handle(self) -> laravel::Result<()> {
        Err(laravel::Error::msg(
            "demo failure: ইচ্ছা করে ব্যর্থ (Class 29 পরীক্ষা)",
        ))
    }
}
