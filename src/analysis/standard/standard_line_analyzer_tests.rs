use super::*;

#[test]
fn test_as_stack_overflow_message() {
    assert_eq!(
        as_stack_overflow_message("thread 'tests::overflow' has overflowed its stack"),
        Some("tests::overflow"),
    );
    assert_eq!(
        as_stack_overflow_message("thread 'tests::overflow' (31634055) has overflowed its stack"),
        Some("tests::overflow"),
    );
    assert_eq!(
        as_stack_overflow_message("thread '<unknown>' (35471082) has overflowed its stack"),
        None,
    );
    assert_eq!(
        as_stack_overflow_message("thread 'main' (35471082) has overflowed its stack"),
        None,
    );
}
