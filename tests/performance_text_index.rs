use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static TRACK: AtomicBool = AtomicBool::new(false);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
struct CountingAllocator;
fn record(size: usize) {
    if TRACK.load(Ordering::Relaxed) {
        CALLS.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(size, Ordering::Relaxed);
    }
}
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record(size);
        unsafe { System.realloc(pointer, layout, size) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;
fn measure<T>(work: impl FnOnce() -> T) -> (T, (usize, usize)) {
    CALLS.store(0, Ordering::Relaxed);
    BYTES.store(0, Ordering::Relaxed);
    TRACK.store(true, Ordering::Relaxed);
    let value = work();
    TRACK.store(false, Ordering::Relaxed);
    let counts = (CALLS.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed));
    (value, counts)
}

use potoo_linotte_interpreter::execute;
#[test]
fn repeated_indexing_does_not_copy_the_full_text() {
    let run = |count: usize| {
        let source = format!(
            "texte est un texte valant \"{}\"\n{}",
            "a".repeat(20_000),
            "affiche texte{19999}\n".repeat(count)
        );
        let mut output = Vec::new();
        let (result, counts) = measure(|| execute(&source, &mut output));
        result.unwrap();
        assert_eq!(output, "a\n".repeat(count).as_bytes());
        counts
    };
    let one = run(1);
    let many = run(100);
    eprintln!("Linotte text indexing: 1={one:?}, 100={many:?}");
    assert!(
        many.1.saturating_sub(one.1) < 1_000_000,
        "text was copied: {one:?} vs {many:?}"
    );
}
