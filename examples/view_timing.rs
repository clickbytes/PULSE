//! Times the view calls the window makes: `cargo run --release --example view_timing -- <repo> [ids...]`.
use pulse::view::{QueueFilter, RevSpec, Session};
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let repo = args.next().expect("usage: view_timing <repo> [ids...]");
    let t = Instant::now();
    let s = Session::open(std::path::Path::new(&repo)).expect("open");
    println!(
        "open            {:>7.1} ms",
        t.elapsed().as_secs_f64() * 1e3
    );
    let t = Instant::now();
    let q = s
        .queue(&RevSpec::Head, &QueueFilter::default())
        .expect("queue");
    println!(
        "queue ({:>3} rows) {:>6.1} ms",
        q.rows.len(),
        t.elapsed().as_secs_f64() * 1e3
    );
    let mut ids: Vec<String> = args.collect();
    if ids.is_empty() {
        ids = q.rows.iter().take(5).map(|r| r.id.clone()).collect();
    }
    for id in ids {
        let t = Instant::now();
        let i = s.inspect(&RevSpec::Head, &id).expect("inspect");
        println!(
            "inspect {id:<8} {:>7.1} ms  (support {}, history {})",
            t.elapsed().as_secs_f64() * 1e3,
            i.support.len(),
            i.history.len()
        );
    }
}
