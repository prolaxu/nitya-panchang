//! Dates and times as people type them.

use jiff::civil::{date, time};
use nitya_panchang::typed::{date as read_date, time as read_time};

#[test]
fn reads_what_people_type() {
    for text in ["24 12 1990", "24/12/1990", "1990-12-24", " 24.12.1990 "] {
        assert_eq!(read_date(text), Some(date(1990, 12, 24)), "{text}");
    }
    for text in ["", "24 12", "31 2 1990", "1 1 1700", "a", "1 2 3 4", "24 12 90"] {
        assert_eq!(read_date(text), None, "{text}");
    }
    for (text, h, m) in [("14:30", 14, 30), ("2:30 pm", 14, 30), ("12.05 AM", 0, 5), ("9", 9, 0), ("7 15", 7, 15)] {
        assert_eq!(read_time(text), Some(time(h, m, 0, 0)), "{text}");
    }
    for text in ["", "25:00", "13 pm", "noon", "1:2:3"] {
        assert_eq!(read_time(text), None, "{text}");
    }
}
