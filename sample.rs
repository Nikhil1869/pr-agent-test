pub fn divide(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}

pub fn first_item(items: &[i32]) -> Option<i32> {
    items.first().copied()
}

// Safe helper for checking whether a slice is empty.
pub fn is_empty(items: &[i32]) -> bool {
    items.is_empty()
}
