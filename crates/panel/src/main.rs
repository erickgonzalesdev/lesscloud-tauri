use panel::{bind_addr, default_dist, serve, serve_service, service_addr};

#[tokio::main]
async fn main() {
    let dist = default_dist();
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--service") {
        let service = args.next().unwrap_or_default();
        let addr = service_addr();
        eprintln!("lesscloud {service} on http://{addr}");
        if let Err(err) = serve_service(addr, dist, service).await {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return;
    }
    let addr = bind_addr();
    eprintln!("lesscloud panel on http://{addr}");
    if let Err(err) = serve(addr, dist).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
