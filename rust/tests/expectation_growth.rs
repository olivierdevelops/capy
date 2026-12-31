//! PLAN-2026-0011 T-01 (INC-2026-0010): the memory used to read nested calls.
//!
//! The lists of "what was expected here" were appended to without a look at what
//! they held, and the memo appended its copy again on each reuse, so a list grew
//! about seven times per level of nesting and filled the machine.
//!
//! One test only: the allocator below counts the whole process.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use capy_core::capy::Library;

/// Live heap bytes, and the highest value since the last reset.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// Past this the process stops, so that a regression cannot fill the machine.
const STOP_AT: usize = 300 << 20;
/// What one parse may add to the live heap.
const LIMIT: usize = 20 << 20;

fn grew(by: usize) {
    let now = LIVE.fetch_add(by, Ordering::Relaxed) + by;
    PEAK.fetch_max(now, Ordering::Relaxed);
    if now > STOP_AT {
        // No formatting here: it would allocate.
        std::process::abort();
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        grew(l.size());
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        if new > l.size() {
            grew(new - l.size());
        } else {
            LIVE.fetch_sub(l.size() - new, Ordering::Relaxed);
        }
        unsafe { System.realloc(p, l, new) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Calls inside calls, with two postfix forms and a separator: several ways to
/// read the same text before one of them is taken.
const LIBRARY: &str = r##"
extension txt

function ret
    bare
    arg literal "return"
    arg capture value call
    write `x`
end

function call
    bare
    arg capture fname ident
    arg literal "("
    arg capture args bang | hash | operand* sep "," join ", "
    arg literal ")"
    write `x`
end

function bang
    bare
    arg capture c call
    arg literal "!"
    write `x`
end

function hash
    bare
    arg capture c call
    arg literal "#"
    write `x`
end

function operand
    bare
    arg capture v call | name | num
    write `x`
end

function num
    bare
    arg capture n int
    write `x`
end

function name
    bare
    arg capture id ident
    write `x`
end
"##;

fn nested(depth: usize, inner: &str, closed: bool) -> String {
    let close = if closed { ")".repeat(depth) } else { String::new() };
    format!("return {}{inner}{close}\n", "f(".repeat(depth))
}

/// The codes of the diagnostics, and the live heap the parse added at its peak.
fn parse(lib: &Library, src: &str) -> (Vec<&'static str>, usize) {
    let before = LIVE.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let parsed = lib.parse(src);
    let added = PEAK.load(Ordering::Relaxed) - before;
    (parsed.diagnostics.iter().map(|d| d.code).collect(), added)
}

#[test]
fn nested_calls_are_read_in_bounded_memory() {
    let lib = Library::new(LIBRARY).expect("the library loads");
    let mut cases = Vec::new();
    for depth in [4, 12, 32] {
        cases.push(("missing comma", depth, nested(depth, "a b", true)));
        cases.push(("missing operand", depth, nested(depth, "a +", true)));
        cases.push(("no closing bracket", depth, nested(depth, "a", false)));
    }
    for depth in [22, 32] {
        cases.push(("correct", depth, nested(depth, "a", true)));
    }

    for (name, depth, src) in cases {
        let (codes, added) = parse(&lib, &src);
        // Past the depth bound (64 levels of the grammar, two per call here)
        // the answer is E0003, whatever else the line holds.
        match (name, depth) {
            ("correct", 22) => assert!(codes.is_empty(), "{name} at {depth}: {codes:?}"),
            (_, 32) => assert!(codes.contains(&"E0003"), "{name} at {depth}: {codes:?}"),
            _ => assert!(!codes.is_empty() && !codes.contains(&"E0003"), "{name} at {depth}: {codes:?}"),
        }
        assert!(added < LIMIT, "{name} at {depth}: {added} bytes of live heap, limit {LIMIT}");
    }
}
