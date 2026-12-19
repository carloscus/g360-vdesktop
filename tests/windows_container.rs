use g360_vdesktop::windows::WindowList;

fn hwnd(value: isize) -> g360_vdesktop::windows::NativeWindow {
    value
}

#[test]
fn a1_duplicate_add_is_rejected() {
    let mut list = WindowList::new();
    let window = hwnd(100);

    assert!(list.add(window));
    assert!(!list.add(window));
    assert_eq!(list.len(), 1);
}

#[test]
fn a2_growth_keeps_exact_length_and_membership() {
    for count in [1_usize, 4, 9, 33] {
        let mut list = WindowList::new();
        for index in 0..count {
            assert!(list.add(hwnd(index as isize + 1)));
        }

        assert_eq!(list.len(), count);
        assert!(list.capacity() >= list.len());
        for index in 0..count {
            assert!(list.contains(hwnd(index as isize + 1)));
        }
    }
}

#[test]
fn a3_new_list_with_one_window_is_not_empty() {
    let mut list = WindowList::new();
    assert!(list.is_empty());

    assert!(list.add(hwnd(1)));
    assert_eq!(list.len(), 1);
    assert!(!list.is_empty());
    assert_eq!(list.as_slice(), &[hwnd(1)]);
}

#[test]
fn a4_removals_preserve_remaining_order() {
    let mut list = WindowList::new();
    for value in [10, 20, 30] {
        list.add(hwnd(value));
    }

    assert!(list.remove(hwnd(10)));
    assert_eq!(list.as_slice(), &[hwnd(20), hwnd(30)]);

    assert!(list.remove(hwnd(20)));
    assert_eq!(list.as_slice(), &[hwnd(30)]);

    assert!(list.remove(hwnd(30)));
    assert!(list.as_slice().is_empty());
}

#[test]
fn a5_removing_absent_window_changes_nothing() {
    let mut list = WindowList::new();
    list.add(hwnd(1));
    list.add(hwnd(2));

    assert!(!list.remove(hwnd(99)));
    assert_eq!(list.len(), 2);
    assert_eq!(list.as_slice(), &[hwnd(1), hwnd(2)]);
}

#[test]
fn a6_clear_and_repeated_cycles_leave_list_empty() {
    let mut list = WindowList::new();
    list.add(hwnd(1));
    list.add(hwnd(2));
    list.clear();
    assert_eq!(list.len(), 0);
    assert!(list.is_empty());

    for index in 0..10_000 {
        let window = hwnd((index + 1) as isize);
        assert!(list.add(window));
        assert!(list.remove(window));
    }
    assert_eq!(list.len(), 0);
    assert!(list.is_empty());
}

#[test]
fn a7_remove_dead_removes_only_dead_windows() {
    let mut list = WindowList::new();
    for value in [10, 20, 30] {
        list.add(hwnd(value));
    }

    let removed = list.remove_dead(|window| window == hwnd(20));

    assert_eq!(removed, 1);
    assert!(list.contains(hwnd(10)));
    assert!(list.contains(hwnd(30)));
    assert!(!list.contains(hwnd(20)));
    assert_eq!(list.as_slice(), &[hwnd(10), hwnd(30)]);
}
