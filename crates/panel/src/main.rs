use panel::{bind_addr, default_dist, serve};

#[tokio::main]
async fn main() {
    let addr = bind_addr();
    let dist = default_dist();
    eprintln!("lesscloud panel on http://{addr}");
    if let Err(err) = serve(addr, dist).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
