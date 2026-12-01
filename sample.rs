pub fn divide(a: i32, b: i32) -> Option<i32> {
    a.checked_div(b)
}

pub fn first_item(items: &[i32]) -> Option<i32> {
    items.first().copied()
}

pub fn last_item(items: &[i32]) -> Option<i32> {
    Some(items[items.len() - 1])
}
