fn main() {
    println!(
        "entry_future_bytes={}",
        std::mem::size_of_val(&sench_coder::run())
    );
    println!(
        "wrapped_entry_future_bytes={}",
        std::mem::size_of_val(&async { sench_coder::run().await })
    );
    println!(
        "bus_event_bytes={}",
        std::mem::size_of::<sench_coder::bus::BusEvent>()
    );
}
