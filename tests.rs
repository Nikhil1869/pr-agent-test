#[path = "sample.rs"]
mod sample;

#[test]
fn divides_valid_numbers() {
    assert_eq!(sample::divide(10, 2), Some(5));
}

#[test]
fn rejects_division_by_zero() {
    assert_eq!(sample::divide(10, 0), None);
}

#[test]
fn rejects_integer_overflow() {
    assert_eq!(sample::divide(i32::MIN, -1), None);
}

#[test]
fn returns_first_item() {
    assert_eq!(sample::first_item(&[10, 20]), Some(10));
}

#[test]
fn handles_empty_slice() {
    assert_eq!(sample::first_item(&[]), None);
}

#[test]
fn returns_last_item() {
    assert_eq!(sample::last_item(&[10, 20]), Some(20));
}

#[test]
fn handles_empty_last_item() {
    assert_eq!(sample::last_item(&[]), None);
}
