use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::thread;
use std::time::Duration;

static DATA: AtomicU64 = AtomicU64::new(0);
static READY: AtomicBool = AtomicBool::new(false);

fn main() {
    thread::spawn(|| {
        DATA.store(123, Relaxed);
        // Everything from before this store.
        READY.store(true, Release);
    });
    
    while !READY.load(Acquire) {
        // without this the while loop might happen multiple times.
        thread::sleep(Duration::from_millis(100));
        //
        println!("waiting...");
    }

    // blocked here unless READY becomes true
    println!("{}", DATA.load(Relaxed));
}
