use super::version_is_windows_7_or_older;

#[test]
fn recognizes_windows_7_and_earlier_versions() {
    assert!(version_is_windows_7_or_older(5, 1));
    assert!(version_is_windows_7_or_older(5, 2));
    assert!(version_is_windows_7_or_older(6, 0));
    assert!(version_is_windows_7_or_older(6, 1));
}

#[test]
fn does_not_treat_windows_8_or_later_as_windows_7() {
    assert!(!version_is_windows_7_or_older(6, 2));
    assert!(!version_is_windows_7_or_older(6, 3));
    assert!(!version_is_windows_7_or_older(10, 0));
    assert!(!version_is_windows_7_or_older(11, 0));
}
