//! Fixture for `structural/rust.yml`. The comment of each function has the hand count.
//! No build compiles this file.

/// CC 1: no decision point.
fn plain() -> i32 {
    1
}

/// CC 11: let-else, if, `&&`, else if, `||`, for, while, two arms (`_` does not count) and if.
fn branching(items: &[i32], flag: bool, limit: Option<i32>) -> i32 {
    let Some(limit) = limit else {
        return 0;
    };
    let mut total = 0;
    if flag && limit > 1 {
        total += 1;
    } else if flag || limit < 0 {
        total += 2;
    }
    for item in items {
        while total < *item {
            total += 1;
        }
    }
    total += match limit {
        1 => 10,
        2 | 3 => 20,
        _ => 0,
    };
    if total > 5 {
        total = 5;
    }
    total
}

/// CC 4: an if with three clauses. `?` and `loop` do not count.
fn chain(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    if let Some(a) = a && a > 1 && let Some(b) = b {
        return Some(a + b);
    }
    Some(a? + loop { break 1 })
}

/// CC 2: the if in the closure counts here.
fn with_closure(items: &[i32]) -> Vec<i32> {
    items
        .iter()
        .map(|item| if *item > 1 { 1 } else { 0 })
        .collect()
}

/// CC 2: the if of `inner` does not count here.
fn outer(flag: bool) -> i32 {
    fn inner(flag: bool) -> i32 {
        if flag { 1 } else { 2 }
    }
    if flag { inner(flag) } else { 0 }
}

/// A trait method with no body is not a callable.
trait Shape {
    /// The area.
    fn area(&self) -> f64;
}

/// CC 2, with a waiver.
///
// slopgate-allow: a fixture for the waiver
fn waived(flag: bool) -> i32 {
    if flag { 1 } else { 0 }
}
