use calendar_date::{Date, DateError, Days, Weekday};

fn d(y: i32, m: u32, day: u32) -> Date {
    Date::new(y, m, day).unwrap()
}

#[test]
fn validation() {
    assert_eq!(Date::new(0, 1, 1), Err(DateError::OutOfRange));
    assert_eq!(Date::new(10000, 1, 1), Err(DateError::OutOfRange));
    assert_eq!(Date::new(2023, 13, 1), Err(DateError::InvalidMonth));
    assert_eq!(Date::new(2023, 0, 1), Err(DateError::InvalidMonth));
    assert_eq!(Date::new(2023, 2, 29), Err(DateError::InvalidDay));
    assert_eq!(Date::new(1900, 2, 29), Err(DateError::InvalidDay));
    assert!(Date::new(2000, 2, 29).is_ok());
    assert!(Date::new(2024, 2, 29).is_ok());
    assert_eq!(Date::new(2024, 4, 31), Err(DateError::InvalidDay));
    assert_eq!(Date::new(2024, 4, 0), Err(DateError::InvalidDay));
}

#[test]
fn parts_weekday_ordinal() {
    let x = d(2024, 2, 9);
    assert_eq!((x.year(), x.month(), x.day()), (2024, 2, 9));
    assert_eq!(d(2000, 1, 1).weekday(), Weekday::Sat);
    assert_eq!(d(2024, 2, 9).weekday(), Weekday::Fri);
    assert_eq!(d(1, 1, 1).weekday(), Weekday::Mon);
    assert_eq!(d(9999, 12, 31).weekday(), Weekday::Fri);
    assert_eq!(d(2024, 12, 31).ordinal(), 366);
    assert_eq!(d(2023, 3, 1).ordinal(), 60);
    let e = d(9999, 12, 31);
    assert_eq!((e.year(), e.month(), e.day()), (9999, 12, 31));
}

#[test]
fn adding_days() {
    assert_eq!(d(2023, 12, 31) + Days(1), d(2024, 1, 1));
    assert_eq!(d(2024, 3, 1) - Days(1), d(2024, 2, 29));
    assert_eq!(d(2024, 1, 1) + Days(-1), d(2023, 12, 31));
    assert_eq!(d(2000, 1, 1) + Days(36525), d(2100, 1, 1));
    assert_eq!(d(2024, 3, 1) - d(2024, 2, 1), 29);
    assert_eq!(d(2023, 1, 1) - d(2024, 1, 1), -365);
    assert_eq!(d(9999, 12, 31) - d(1, 1, 1), 3652058);
}

#[test]
#[should_panic(expected = "date out of range")]
fn adding_past_the_end_panics() {
    let _ = d(9999, 12, 31) + Days(1);
}

#[test]
#[should_panic(expected = "date out of range")]
fn subtracting_before_the_start_panics() {
    let _ = d(1, 1, 1) - Days(1);
}

#[test]
fn months() {
    assert_eq!(d(2024, 1, 31).add_months(1), Ok(d(2024, 2, 29)));
    assert_eq!(d(2023, 1, 31).add_months(1), Ok(d(2023, 2, 28)));
    assert_eq!(d(2024, 3, 31).add_months(-1), Ok(d(2024, 2, 29)));
    assert_eq!(d(2024, 11, 15).add_months(3), Ok(d(2025, 2, 15)));
    assert_eq!(d(2024, 1, 15).add_months(-13), Ok(d(2022, 12, 15)));
    assert_eq!(d(9999, 12, 1).add_months(1), Err(DateError::OutOfRange));
    assert_eq!(d(1, 1, 1).add_months(-1), Err(DateError::OutOfRange));
}

#[test]
fn order_display_parse() {
    let mut v = vec![d(2024, 1, 2), d(1999, 12, 31), d(2024, 1, 1)];
    v.sort();
    assert_eq!(v, vec![d(1999, 12, 31), d(2024, 1, 1), d(2024, 1, 2)]);
    assert_eq!(d(42, 1, 1).to_string(), "0042-01-01");
    assert_eq!(d(2024, 2, 9).to_string(), "2024-02-09");
    assert_eq!("2024-02-09".parse::<Date>(), Ok(d(2024, 2, 9)));
    assert_eq!("2023-02-29".parse::<Date>(), Err(DateError::InvalidDay));
    assert_eq!("2023-13-01".parse::<Date>(), Err(DateError::InvalidMonth));
    assert_eq!("0000-01-01".parse::<Date>(), Err(DateError::OutOfRange));
    for bad in ["2024-2-09", "24-02-09", "2024/02/09", "2024-02-09 ", "+024-02-09", "2024-0a-09", ""] {
        assert_eq!(bad.parse::<Date>(), Err(DateError::Format), "{bad:?}");
    }
    assert_eq!(DateError::Format.to_string(), "expected YYYY-MM-DD");
    let e: Box<dyn std::error::Error> = Box::new(DateError::OutOfRange);
    assert_eq!(e.to_string(), "year out of range");
}
