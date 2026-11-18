mod ccc;
mod ccrl;
mod db;
mod discord;
mod engine_filter;
mod log;
mod pgn;
mod tcec;

fn main() {
    db::run_migrations().expect("Unable to run database migrations");

    let ccrl = std::thread::Builder::new()
        .name("ccrl".into())
        .spawn(|| {
            if let Err(e) = std::panic::catch_unwind(|| {
                let _ = ccrl::run();
            }) {
                eprintln!("[ccrl] panic: {:?}", e);
            }
        })
        .unwrap();

    let tcec = std::thread::Builder::new()
        .name("tcec".into())
        .spawn(|| {
            if let Err(e) = std::panic::catch_unwind(|| {
                let _ = tcec::run();
            }) {
                eprintln!("[tcec] panic: {:?}", e);
            }
        })
        .unwrap();

    let ccc = std::thread::Builder::new()
        .name("ccc".into())
        .spawn(|| {
            if let Err(e) = std::panic::catch_unwind(|| {
                let _ = ccc::run();
            }) {
                eprintln!("[ccc] panic: {:?}", e);
            }
        })
        .unwrap();

    let _ = ccrl.join();
    let _ = tcec.join();
    let _ = ccc.join();
}
